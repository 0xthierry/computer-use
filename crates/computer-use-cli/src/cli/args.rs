use computer_use_core::{
    ClickRequest, DragRequest, ErrorBody, ErrorCode, MouseButton, ScrollDirection, ScrollRequest,
};

use super::schema::{CliMouseButton, ClickArgs, ClickTargetArgs, DragArgs, ScrollArgs, TypeArgs};

pub(crate) fn mouse_button(button: CliMouseButton) -> MouseButton {
    match button {
        CliMouseButton::Left => MouseButton::Left,
        CliMouseButton::Right => MouseButton::Right,
        CliMouseButton::Middle => MouseButton::Middle,
    }
}

pub(crate) fn click_request(args: &ClickArgs) -> Result<ClickRequest, ErrorBody> {
    validate_click_target(&args.target, args.y)?;
    Ok(ClickRequest {
        target: args.target.clone(),
        y: args.y,
        button: mouse_button(args.button),
        count: args.count.max(1),
    })
}

pub(crate) fn click_target_request(
    args: &ClickTargetArgs,
    button: MouseButton,
    count: u8,
) -> Result<ClickRequest, ErrorBody> {
    validate_click_target(&args.target, args.y)?;
    Ok(ClickRequest {
        target: args.target.clone(),
        y: args.y,
        button,
        count,
    })
}

pub(crate) fn type_parts(args: &TypeArgs) -> (Option<String>, String) {
    match &args.text {
        Some(text) => (Some(args.text_or_target.clone()), text.clone()),
        None => (None, args.text_or_target.clone()),
    }
}

pub(crate) fn scroll_request(args: &ScrollArgs) -> Result<ScrollRequest, ErrorBody> {
    if let Some(direction) = parse_direction(&args.target_or_direction) {
        return Ok(ScrollRequest {
            target: None,
            direction,
            amount: parse_amount(args.direction_or_amount.as_deref())?,
        });
    }

    let direction_text = args.direction_or_amount.as_deref().ok_or_else(|| {
        invalid_args("scroll with a target requires a direction: scroll @e1 down [amount]")
    })?;
    let direction = parse_direction(direction_text)
        .ok_or_else(|| invalid_args("scroll direction must be one of up, down, left, or right"))?;
    Ok(ScrollRequest {
        target: Some(args.target_or_direction.clone()),
        direction,
        amount: args.amount.unwrap_or(1.0),
    })
}

pub(crate) fn drag_request(args: &DragArgs) -> Result<DragRequest, ErrorBody> {
    let coordinate_mode = args.third.is_some() || args.fourth.is_some();
    if coordinate_mode && (args.third.is_none() || args.fourth.is_none()) {
        return Err(invalid_args(
            "drag coordinates require four values: drag x1 y1 x2 y2",
        ));
    }
    if coordinate_mode {
        validate_number(&args.start, "start x")?;
        validate_number(&args.second, "start y")?;
        validate_number(args.third.as_deref().unwrap_or_default(), "end x")?;
        validate_number(args.fourth.as_deref().unwrap_or_default(), "end y")?;
    } else if !looks_like_ref(&args.start) || !looks_like_ref(&args.second) {
        return Err(invalid_args(
            "drag requires either four coordinates or two refs such as drag @e1 @e2",
        ));
    }
    Ok(DragRequest {
        start: args.start.clone(),
        start_y_or_end: args.second.clone(),
        end_x: args.third.clone(),
        end_y: args.fourth.clone(),
        duration_ms: args.duration_ms,
        steps: args.steps,
    })
}

pub(crate) fn approval_scope(session_flag: bool, persist: bool) -> Result<&'static str, ErrorBody> {
    if session_flag && persist {
        return Err(invalid_args(
            "approvals add accepts exactly one of --session-approval or --persist",
        ));
    }
    if persist {
        Ok("persist")
    } else {
        Ok("session")
    }
}

fn validate_click_target(target: &str, y: Option<f64>) -> Result<(), ErrorBody> {
    match (looks_like_ref(target), y) {
        (true, Some(_)) => Err(invalid_args(
            "ref targets cannot be combined with a y coordinate; use click @e1 or click x y",
        )),
        (false, Some(_)) => validate_number(target, "x coordinate"),
        (false, None) if target.parse::<f64>().is_ok() => Err(invalid_args(
            "coordinate clicks require both x and y: click x y",
        )),
        _ => Ok(()),
    }
}

fn parse_amount(value: Option<&str>) -> Result<f64, ErrorBody> {
    match value {
        Some(text) => text
            .parse::<f64>()
            .map_err(|_| invalid_args("scroll amount must be a number")),
        None => Ok(1.0),
    }
}

fn parse_direction(value: &str) -> Option<ScrollDirection> {
    match value.to_ascii_lowercase().as_str() {
        "up" => Some(ScrollDirection::Up),
        "down" => Some(ScrollDirection::Down),
        "left" => Some(ScrollDirection::Left),
        "right" => Some(ScrollDirection::Right),
        _ => None,
    }
}

fn validate_number(value: &str, name: &str) -> Result<(), ErrorBody> {
    value
        .parse::<f64>()
        .map(|_| ())
        .map_err(|_| invalid_args(format!("{name} must be a number")))
}

fn looks_like_ref(value: &str) -> bool {
    let normalized = value.trim_start_matches('@');
    normalized
        .strip_prefix('e')
        .is_some_and(|digits| !digits.is_empty() && digits.chars().all(|ch| ch.is_ascii_digit()))
}

fn invalid_args(message: impl Into<String>) -> ErrorBody {
    ErrorBody::new(ErrorCode::InvalidArguments, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scroll_with_target_and_without_target() {
        let plain = scroll_request(&ScrollArgs {
            target_or_direction: "down".to_string(),
            direction_or_amount: Some("0.5".to_string()),
            amount: None,
        })
        .expect("plain scroll parses");
        assert_eq!(plain.target, None);
        assert_eq!(plain.amount, 0.5);

        let targeted = scroll_request(&ScrollArgs {
            target_or_direction: "@e1".to_string(),
            direction_or_amount: Some("up".to_string()),
            amount: Some(2.0),
        })
        .expect("targeted scroll parses");
        assert_eq!(targeted.target.as_deref(), Some("@e1"));
    }

    #[test]
    fn rejects_mixed_ref_and_coordinate_click() {
        let args = ClickArgs {
            target: "@e1".to_string(),
            y: Some(10.0),
            button: CliMouseButton::Left,
            count: 1,
        };
        assert!(click_request(&args).is_err());
    }

    #[test]
    fn defaults_approvals_add_to_session_scope() {
        assert_eq!(approval_scope(false, false).expect("scope"), "session");
        assert!(approval_scope(true, true).is_err());
    }
}
