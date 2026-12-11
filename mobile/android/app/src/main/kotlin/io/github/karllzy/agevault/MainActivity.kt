package io.github.karllzy.agevault

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.OpenableColumns
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import java.io.File

/**
 * Receives files other apps share to AgeVault or open with it.
 *
 * The URIs are kept until the Dart side asks for them with `take`; they are then copied into
 * the app's workspace, since the Rust core cannot open `content://` URIs. When a share
 * arrives while the app is already running, `incoming` tells the Dart side to ask.
 */
class MainActivity : FlutterActivity() {
    private val pending = mutableListOf<Uri>()
    private var pendingText: String? = null
    private var channel: MethodChannel? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // A restored activity or a launch from Recents carries the old intent again.
        val fromHistory = intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (savedInstanceState == null && !fromHistory) receive(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        if (receive(intent)) channel?.invokeMethod("incoming", null)
    }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        FileBridge(flutterEngine.dartExecutor.binaryMessenger, contentResolver)
        channel = MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "agevault/share").apply {
            setMethodCallHandler { call, result ->
                when (call.method) {
                    "take" -> take(call.argument<String>("dir")!!, result)
                    else -> result.notImplemented()
                }
            }
        }
    }

    /** Remembers what [intent] carries. Returns true when it carried anything. */
    private fun receive(intent: Intent?): Boolean {
        intent ?: return false
        val uris = when (intent.action) {
            Intent.ACTION_VIEW -> listOfNotNull(intent.data)
            Intent.ACTION_SEND -> listOfNotNull(stream(intent))
            Intent.ACTION_SEND_MULTIPLE -> streams(intent)
            else -> emptyList()
        }
        val text = if (intent.action == Intent.ACTION_SEND && uris.isEmpty()) {
            intent.getStringExtra(Intent.EXTRA_TEXT)
        } else null
        pending.addAll(uris)
        if (text != null) pendingText = text
        return uris.isNotEmpty() || text != null
    }

    @Suppress("DEPRECATION")
    private fun stream(intent: Intent): Uri? =
        if (Build.VERSION.SDK_INT >= 33) intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
        else intent.getParcelableExtra(Intent.EXTRA_STREAM)

    @Suppress("DEPRECATION")
    private fun streams(intent: Intent): List<Uri> =
        (if (Build.VERSION.SDK_INT >= 33) intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM, Uri::class.java)
        else intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM)) ?: emptyList()

    /**
     * Copies the pending files into their own directories under [dir], off the main thread,
     * and answers with `{files: [{name, path, size}], text, failed}`.
     */
    private fun take(dir: String, result: MethodChannel.Result) {
        val uris = pending.toList()
        val text = pendingText
        pending.clear()
        pendingText = null
        val main = Handler(Looper.getMainLooper())
        Thread {
            val files = mutableListOf<Map<String, Any>>()
            var failed = 0
            val stamp = System.currentTimeMillis()
            uris.forEachIndexed { i, uri ->
                try {
                    val name = safeName(displayName(uri))
                    val target = File(dir, "in-share-$stamp-$i").apply { mkdirs() }
                    val dest = File(target, name)
                    contentResolver.openInputStream(uri)!!.use { input ->
                        dest.outputStream().use { input.copyTo(it) }
                    }
                    files.add(mapOf("name" to name, "path" to dest.path, "size" to dest.length()))
                } catch (e: Exception) {
                    failed++
                }
            }
            main.post {
                result.success(mapOf("files" to files, "text" to text, "failed" to failed))
            }
        }.start()
    }

    private fun displayName(uri: Uri): String {
        try {
            contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
                if (c.moveToFirst() && !c.isNull(0)) return c.getString(0)
            }
        } catch (_: Exception) {
        }
        return uri.lastPathSegment?.substringAfterLast('/') ?: "file"
    }

    private fun safeName(name: String): String {
        val n = name.replace('/', '_').replace('\\', '_')
        return if (n.isEmpty() || n == "." || n == "..") "file" else n
    }
}
