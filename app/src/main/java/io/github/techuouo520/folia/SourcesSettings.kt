package io.github.techuouo520.folia

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import io.github.techuouo520.folia.bridge.FoliaBridge
import io.github.techuouo520.folia.spatial.sceneInk
import org.json.JSONObject

/**
 * 音源管理：导入 / 启用 / 删除 LX（落雪）格式的自定义音源脚本。
 * "落雪" 等音源以 .js 形式导入即可（LX 自定义音源协议，由 folia-omni 的 lx 引擎执行）。
 */
@Composable
internal fun SourcesGroup(bridge: FoliaBridge, dark: Boolean, interactive: Boolean) {
    val context = LocalContext.current
    val ink = sceneInk(dark)
    val accent = MaterialTheme.colorScheme.primary
    var json by remember { mutableStateOf(runCatching { bridge.customSources() }.getOrDefault("{}")) }
    var customOnly by remember { mutableStateOf(runCatching { bridge.customSourceOnly() }.getOrDefault(false)) }
    var message by remember { mutableStateOf<String?>(null) }

    fun reload() {
        json = runCatching { bridge.customSources() }.getOrDefault(json)
        customOnly = runCatching { bridge.customSourceOnly() }.getOrDefault(customOnly)
    }

    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            val code = runCatching {
                context.contentResolver.openInputStream(uri)?.use { it.readBytes().decodeToString() }
            }.getOrNull()
            if (code.isNullOrBlank()) {
                message = "读取文件失败"
            } else {
                val result = runCatching { bridge.importSourceJs(code) }
                message = result.fold({ "已导入音源" }, { it.message ?: "导入失败" })
                reload()
            }
        }
    }

    val root = runCatching { JSONObject(json) }.getOrNull()
    val scripts = root?.optJSONArray("scripts")
    val enabledIds = HashSet<String>()
    root?.optJSONArray("enabled")?.let { arr -> for (i in 0 until arr.length()) enabledIds.add(arr.optString(i)) }

    WindowGroup("音源", dark) {
        // 仅使用自定义音源
        Row(
            Modifier.fillMaxWidth().heightIn(min = 64.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Column(Modifier.weight(1f).padding(vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                WindowText("仅用自定义音源", ink, 15, FontWeight.Medium, lineHeight = 22)
                WindowText("只从下方已启用的音源取歌", ink.copy(alpha = .55f), 12, lineHeight = 18)
            }
            Switch(checked = customOnly, onCheckedChange = { value ->
                runCatching { bridge.setCustomSourceOnly(value) }
                reload()
            })
        }

        // 导入按钮
        val importInteraction = remember { MutableInteractionSource() }
        Row(
            Modifier.fillMaxWidth().heightIn(min = 56.dp).clickable(
                interactionSource = importInteraction,
                indication = null,
            ) { launcher.launch(arrayOf("application/javascript", "text/plain", "*/*")) },
            verticalAlignment = Alignment.CenterVertically,
        ) {
            WindowText("＋ 导入 .js 音源文件（落雪 / LX）", accent, 14, FontWeight.Medium, lineHeight = 21)
        }

        message?.let { WindowText(it, ink.copy(alpha = .6f), 12, lineHeight = 18) }

        if (scripts == null || scripts.length() == 0) {
            WindowText("尚未导入音源", ink.copy(alpha = .5f), 13, lineHeight = 20)
        } else {
            for (i in 0 until scripts.length()) {
                val obj = scripts.optJSONObject(i) ?: continue
                val id = obj.optString("id")
                val name = obj.optJSONObject("metadata")?.optString("name").orEmpty().ifBlank { id }
                val enabled = enabledIds.contains(id)
                Row(
                    Modifier.fillMaxWidth().heightIn(min = 60.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Column(Modifier.weight(1f).padding(vertical = 8.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        WindowText(name, ink, 15, FontWeight.Medium, lineHeight = 22)
                        WindowText(id, ink.copy(alpha = .5f), 12, lineHeight = 18)
                    }
                    Switch(checked = enabled, onCheckedChange = { value ->
                        runCatching { bridge.enableSource(id, value) }
                        reload()
                    })
                    val delInteraction = remember(id) { MutableInteractionSource() }
                    Row(
                        Modifier.clickable(interactionSource = delInteraction, indication = null) {
                            runCatching { bridge.removeSource(id) }
                            reload()
                        }.padding(8.dp),
                    ) {
                        WindowText("删除", ink.copy(alpha = .6f), 13, lineHeight = 20)
                    }
                }
            }
        }
    }
}
