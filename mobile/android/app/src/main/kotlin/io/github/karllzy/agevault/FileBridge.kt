package io.github.karllzy.agevault

import android.content.ContentResolver
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import io.flutter.plugin.common.BinaryMessenger
import io.flutter.plugin.common.MethodChannel
import java.io.File

/**
 * Folders through the Storage Access Framework, which hands out tree URIs that only the
 * content resolver can read or write.
 *
 * - `copyTree(uri, dir)` copies a picked folder into [dir] and answers
 *   `{name, path, size, files}`.
 * - `saveToTree(uri, paths)` copies files and folders into a picked folder and answers how
 *   many were saved. The provider renames an item whose name is taken.
 *
 * Both run off the main thread.
 */
class FileBridge(messenger: BinaryMessenger, private val resolver: ContentResolver) {
    private val main = Handler(Looper.getMainLooper())

    init {
        MethodChannel(messenger, "agevault/files").setMethodCallHandler { call, result ->
            when (call.method) {
                "copyTree" -> work(result) {
                    copyTree(Uri.parse(call.argument<String>("uri")!!), File(call.argument<String>("dir")!!))
                }
                "saveToTree" -> work(result) {
                    saveToTree(Uri.parse(call.argument<String>("uri")!!), call.argument<List<String>>("paths")!!)
                }
                else -> result.notImplemented()
            }
        }
    }

    private fun work(result: MethodChannel.Result, job: () -> Any) {
        Thread {
            try {
                val value = job()
                main.post { result.success(value) }
            } catch (e: Exception) {
                main.post { result.error("io", e.message ?: e.toString(), null) }
            }
        }.start()
    }

    private fun copyTree(tree: Uri, dir: File): Map<String, Any> {
        val rootId = DocumentsContract.getTreeDocumentId(tree)
        val name = safeName(nameOf(DocumentsContract.buildDocumentUriUsingTree(tree, rootId)) ?: "Folder")
        val dest = File(dir, name).apply { mkdirs() }
        var size = 0L
        var files = 0
        fun walk(docId: String, to: File) {
            val children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, docId)
            val cols = arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE)
            resolver.query(children, cols, null, null, null)?.use { c ->
                while (c.moveToNext()) {
                    val id = c.getString(0)
                    val child = File(to, safeName(c.getString(1) ?: "file"))
                    if (c.getString(2) == Document.MIME_TYPE_DIR) {
                        child.mkdirs()
                        walk(id, child)
                    } else {
                        resolver.openInputStream(DocumentsContract.buildDocumentUriUsingTree(tree, id))!!.use { input ->
                            child.outputStream().use { input.copyTo(it) }
                        }
                        size += child.length()
                        files++
                    }
                }
            }
        }
        walk(rootId, dest)
        return mapOf("name" to name, "path" to dest.path, "size" to size, "files" to files)
    }

    private fun saveToTree(tree: Uri, paths: List<String>): Int {
        val root = DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))
        fun put(src: File, parent: Uri) {
            if (src.isDirectory) {
                val made = DocumentsContract.createDocument(resolver, parent, Document.MIME_TYPE_DIR, src.name)
                    ?: throw IllegalStateException("Cannot create ${src.name}")
                src.listFiles()?.sortedBy { it.name }?.forEach { put(it, made) }
            } else {
                val made = DocumentsContract.createDocument(resolver, parent, "application/octet-stream", src.name)
                    ?: throw IllegalStateException("Cannot create ${src.name}")
                resolver.openOutputStream(made)!!.use { out -> src.inputStream().use { it.copyTo(out) } }
            }
        }
        paths.forEach { put(File(it), root) }
        return paths.size
    }

    private fun nameOf(doc: Uri): String? =
        resolver.query(doc, arrayOf(Document.COLUMN_DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) c.getString(0) else null
        }

    private fun safeName(name: String): String {
        val n = name.replace('/', '_').replace('\\', '_')
        return if (n.isEmpty() || n == "." || n == "..") "file" else n
    }
}
