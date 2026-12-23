import UIKit
import Capacitor

// Built-in engine: crates/onetagger-mobile/src/lib.rs and crates/onetagger-mobile-ios/src/lib.rs
@_silgen_name("xtagger_engine_start")
private func xtagger_engine_start(_ dataDir: UnsafePointer<CChar>?, _ musicDir: UnsafePointer<CChar>?) -> Int32

/// Bridge to the built-in XTagger engine. Standalone mode runs the full
/// engine on 127.0.0.1 inside the app process.
@objc(XTaggerEnginePlugin)
public class XTaggerEnginePlugin: CAPPlugin, CAPBridgedPlugin {
    public let identifier = "XTaggerEnginePlugin"
    public let jsName = "XTaggerEngine"
    public let pluginMethods: [CAPPluginMethod] = [
        CAPPluginMethod(name: "start", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "storageStatus", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "requestStorage", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "openUrl", returnType: CAPPluginReturnPromise)
    ]

    @objc func start(_ call: CAPPluginCall) {
        // Start the engine off the main thread. It binds 127.0.0.1 and returns at once.
        DispatchQueue.global(qos: .userInitiated).async {
            let fm = FileManager.default
            guard let docs = fm.urls(for: .documentDirectory, in: .userDomainMask).first else {
                DispatchQueue.main.async { call.reject("No Documents folder") }
                return
            }
            let data: URL
            if let support = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask).first {
                data = support.appendingPathComponent("XTagger", isDirectory: true)
            } else {
                data = docs.appendingPathComponent(".xtagger", isDirectory: true)
            }
            try? fm.createDirectory(at: data, withIntermediateDirectories: true)
            let port = data.path.withCString { dataPtr in
                docs.path.withCString { musicPtr in
                    xtagger_engine_start(dataPtr, musicPtr)
                }
            }
            if port <= 0 {
                DispatchQueue.main.async {
                    call.reject("The built-in engine did not start (code \(port))")
                }
                return
            }
            let result: [String: Any] = [
                "port": Int(port),
                "url": "http://127.0.0.1:\(port)",
                "musicDir": docs.path
            ]
            DispatchQueue.main.async { call.resolve(result) }
        }
    }

    @objc func storageStatus(_ call: CAPPluginCall) {
        call.resolve(["granted": true])
    }

    @objc func requestStorage(_ call: CAPPluginCall) {
        call.resolve()
    }

    @objc func openUrl(_ call: CAPPluginCall) {
        guard let raw = call.getString("url"), let url = URL(string: raw) else {
            call.reject("Missing url")
            return
        }
        DispatchQueue.main.async {
            UIApplication.shared.open(url, options: [:]) { ok in
                DispatchQueue.main.async {
                    if ok {
                        call.resolve()
                    } else {
                        call.reject("Cannot open the link")
                    }
                }
            }
        }
    }
}

/// Registers the engine plugin when the Capacitor bridge is ready
class XTaggerBridgeViewController: CAPBridgeViewController {
    override open func capacitorDidLoad() {
        bridge?.registerPluginInstance(XTaggerEnginePlugin())
    }
}

class SceneDelegate: UIResponder, UIWindowSceneDelegate {
    var window: UIWindow?

    func scene(_ scene: UIScene, willConnectTo session: UISceneSession, options connectionOptions: UIScene.ConnectionOptions) {
        guard let windowScene = scene as? UIWindowScene else { return }

        window = UIWindow(windowScene: windowScene)
        window?.rootViewController = XTaggerBridgeViewController()
        window?.makeKeyAndVisible()

        SceneDelegateProxy.shared.scene(scene, willConnectTo: session, options: connectionOptions)
    }

    func scene(_ scene: UIScene, openURLContexts URLContexts: Set<UIOpenURLContext>) {
        SceneDelegateProxy.shared.scene(scene, openURLContexts: URLContexts)
    }

    func scene(_ scene: UIScene, continue userActivity: NSUserActivity) {
        SceneDelegateProxy.shared.scene(scene, continue: userActivity)
    }
}
