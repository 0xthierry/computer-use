import Foundation

func printJSON<T: Encodable>(_ value: T) {
    let encoder = JSONEncoder()
    encoder.outputFormatting = [.prettyPrinted, .sortedKeys]
    do {
        let data = try encoder.encode(value)
        FileHandle.standardOutput.write(data)
        FileHandle.standardOutput.write(Data("\n".utf8))
    } catch {
        fputs("{\"success\":false,\"error\":{\"code\":\"encode_error\",\"message\":\"", stderr)
        fputs(error.localizedDescription, stderr)
        fputs("\"}}\n", stderr)
    }
}

func success<T: Encodable>(_ data: T) {
    printJSON(StandardResponse(success: true, data: data, error: Optional<ErrorBody>.none))
}

func failure(_ error: ErrorBody, exitCode: Int32 = 1) -> Never {
    printJSON(StandardResponse<EmptyData>(success: false, data: nil, error: error))
    exit(exitCode)
}

func runJSONRequest() {
    do {
        let input = FileHandle.standardInput.readDataToEndOfFile()
        let request = try JSONDecoder().decode(HelperRequest.self, from: input)
        try dispatch(request)
    } catch let error as ErrorBody {
        failure(error)
    } catch {
        failure(ErrorBody(code: "invalid_arguments", message: error.localizedDescription))
    }
}

let args = Array(CommandLine.arguments.dropFirst())
let command = args.first ?? "status"

switch command {
case "json": runJSONRequest()
case "status", "permissions": success(permissionStatus(prompt: args.contains("--prompt")))
case "request-screen-capture": success(requestPermission("screen_recording"))
case "list_apps": success(AppsData(apps: listApps()))
default:
    failure(ErrorBody(code: "unknown_command", message: "Unknown helper command: \(command)"), exitCode: 64)
}
