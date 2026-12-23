package io.github.shido275.xtagger;

import android.os.Bundle;
import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {
    @Override
    public void onCreate(Bundle savedInstanceState) {
        // Built-in engine bridge, used in standalone mode
        registerPlugin(XTaggerEnginePlugin.class);
        super.onCreate(savedInstanceState);
    }
}
