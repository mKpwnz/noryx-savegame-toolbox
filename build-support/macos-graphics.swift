import Foundation
import CoreGraphics
import Metal

let allDevices = MTLCopyAllDevices()
let devices = Array(allDevices.prefix(16))
#if arch(x86_64)
let hostArchitecture = "x86_64"
#elseif arch(arm64)
let hostArchitecture = "arm64"
#else
let hostArchitecture = "unknown"
#endif
let report: [String: Any] = [
    "host_architecture": hostArchitecture,
    "metal_device_count": allDevices.count,
    "metal_devices": devices.map { String($0.name.prefix(128)) },
    "metal_device_present": !allDevices.isEmpty,
    "gui_tested": false
]
let json = try JSONSerialization.data(withJSONObject: report, options: [.prettyPrinted, .sortedKeys])
FileHandle.standardOutput.write(json)
FileHandle.standardOutput.write(Data("\n".utf8))
if allDevices.isEmpty {
    FileHandle.standardError.write(Data("No Metal GPU is visible to this runner session. GPUI cannot open its renderer here. A successful build/asset check does not validate GUI startup.\n".utf8))
}
