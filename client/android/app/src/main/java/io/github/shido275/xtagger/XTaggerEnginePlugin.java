package io.github.shido275.xtagger;

import android.Manifest;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.os.Build;
import android.os.Environment;
import android.provider.Settings;

import androidx.core.app.ActivityCompat;
import androidx.core.content.ContextCompat;

import com.getcapacitor.JSObject;
import com.getcapacitor.Plugin;
import com.getcapacitor.PluginCall;
import com.getcapacitor.PluginMethod;
import com.getcapacitor.annotation.CapacitorPlugin;

import java.io.File;

/**
 * Bridge to the built-in XTagger engine (crates/onetagger-mobile-android).
 * Standalone mode runs the full engine on 127.0.0.1 inside the app process.
 */
@CapacitorPlugin(name = "XTaggerEngine")
public class XTaggerEnginePlugin extends Plugin {
    static {
        // oboe (audio backend) is C++: load the packaged C++ runtime first
        System.loadLibrary("c++_shared");
        System.loadLibrary("xtagger_engine");
    }

    // Rust: crates/onetagger-mobile-android/src/lib.rs
    private native int nativeStart(String dataDir, String musicDir);

    @PluginMethod
    public void start(PluginCall call) {
        // Start the engine off the UI thread. It binds 127.0.0.1 and returns at once.
        new Thread(() -> {
            try {
                File data = new File(getContext().getFilesDir(), "engine");
                if (!data.exists()) {
                    data.mkdirs();
                }
                // Shared storage root: the Music folder lives inside it. Fall back to
                // the root when the device has no Music folder yet.
                File music = Environment.getExternalStoragePublicDirectory(Environment.DIRECTORY_MUSIC);
                if (!music.exists()) {
                    music = Environment.getExternalStorageDirectory();
                }
                String musicPath = music.getAbsolutePath();
                int port = nativeStart(data.getAbsolutePath(), musicPath);
                if (port <= 0) {
                    call.reject("The built-in engine did not start (code " + port + ")");
                    return;
                }
                JSObject ret = new JSObject();
                ret.put("port", port);
                ret.put("url", "http://127.0.0.1:" + port);
                ret.put("musicDir", musicPath);
                call.resolve(ret);
            } catch (Throwable t) {
                call.reject(t.getMessage() != null ? t.getMessage() : "Engine start failed");
            }
        }, "xtagger-engine").start();
    }

    @PluginMethod
    public void storageStatus(PluginCall call) {
        JSObject ret = new JSObject();
        ret.put("granted", hasStorageAccess());
        call.resolve(ret);
    }

    @PluginMethod
    public void requestStorage(PluginCall call) {
        // Plugin methods run off the UI thread; the system screens need the UI thread
        getActivity().runOnUiThread(() -> {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                try {
                    Intent intent = new Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION);
                    intent.setData(Uri.parse("package:" + getContext().getPackageName()));
                    getActivity().startActivity(intent);
                } catch (Exception e) {
                    Intent intent = new Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION);
                    getActivity().startActivity(intent);
                }
            } else {
                ActivityCompat.requestPermissions(getActivity(), new String[] {
                    Manifest.permission.READ_EXTERNAL_STORAGE,
                    Manifest.permission.WRITE_EXTERNAL_STORAGE
                }, 4701);
            }
        });
        call.resolve();
    }

    @PluginMethod
    public void openUrl(PluginCall call) {
        String url = call.getString("url");
        if (url == null) {
            call.reject("Missing url");
            return;
        }
        // Plugin methods run off the UI thread; startActivity needs the UI thread
        getActivity().runOnUiThread(() -> {
            try {
                Intent intent = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
                intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                getContext().startActivity(intent);
                call.resolve();
            } catch (Throwable t) {
                call.reject(t.getMessage() != null ? t.getMessage() : "Cannot open the link");
            }
        });
    }

    private boolean hasStorageAccess() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            return Environment.isExternalStorageManager();
        }
        return ContextCompat.checkSelfPermission(getContext(), Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED
            && ContextCompat.checkSelfPermission(getContext(), Manifest.permission.WRITE_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED;
    }
}
