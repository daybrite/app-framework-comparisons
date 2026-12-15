package androidx.compose.material3.samples

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.clickable
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.*
import androidx.compose.material3.catalog.library.model.Example
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp

internal class Category(val title: Int, val examples: List<Example>, val titles: List<Int>) {
    init { require(examples.size == titles.size) }
}

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { Browser() }
    }
}

@Composable
private fun Browser() {
    var theme by rememberSaveable { mutableIntStateOf(0) }
    var category by rememberSaveable { mutableIntStateOf(-1) }
    var index by rememberSaveable { mutableIntStateOf(-1) }
    var query by rememberSaveable { mutableStateOf("") }
    val group = catalog.getOrNull(category)
    val dark = if (theme == 0) isSystemInDarkTheme() else theme == 2
    val matches = mutableMapOf<Int, List<Int>>()
    val filter = query.trim()
    for ((i, item) in catalog.withIndex()) {
        val all = stringResource(item.title).contains(filter, true)
        val hits = item.titles.indices.filter { j ->
            all || item.examples[j].name.contains(filter.replace(" ", ""), true) ||
                stringResource(item.titles[j]).contains(filter, true)
        }
        if (hits.isNotEmpty()) matches[i] = hits
    }
    val home = key(filter) { rememberLazyListState() }
    val section = key(category) { rememberLazyListState() }
    fun back() {
        if (index >= 0) index = -1 else category = -1
    }
    BackHandler(group != null) { back() }
    MaterialTheme(colorScheme = if (dark) darkColorScheme() else lightColorScheme()) {
        Surface(Modifier.fillMaxSize()) {
            Column(Modifier.safeDrawingPadding().imePadding()) {
                Row(Modifier.fillMaxWidth().padding(horizontal = 12.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically) {
                    if (group != null) IconButton(onClick = ::back) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, stringResource(R.string.back))
                    }
                    Text(stringResource(group?.title ?: R.string.catalog), Modifier.weight(1f),
                        style = MaterialTheme.typography.titleLarge)
                    Text(stringResource(R.string.framework), color = MaterialTheme.colorScheme.primary,
                        style = MaterialTheme.typography.labelLarge)
                    TextButton(onClick = { theme = (theme + 1) % 3 }) {
                        Text(stringResource(listOf(R.string.system, R.string.light, R.string.dark)[theme]))
                    }
                }
                if (group != null && index >= 0) {
                    Text(stringResource(group.titles[index]), Modifier.padding(16.dp),
                        style = MaterialTheme.typography.titleMedium)
                    val adjustment = when (group.examples[index].name) {
                        "OvershootScrollFieldSample", "FlingScrollFieldSample" -> R.string.scroll_limit
                        "ListDetailPaneScaffoldSampleWithExtraPaneLevitatedAsDialog" -> R.string.pane_limit
                        else -> null
                    }
                    adjustment?.let {
                        Text(stringResource(it), Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                            style = MaterialTheme.typography.bodySmall)
                    }
                    HorizontalDivider()
                    Box(Modifier.fillMaxWidth().weight(1f), contentAlignment = Alignment.Center) {
                        key(category, index) { group.examples[index].content() }
                    }
                    HorizontalDivider()
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
                        TextButton(enabled = index > 0, onClick = { index-- }) {
                            Text(stringResource(R.string.previous))
                        }
                        TextButton(enabled = index < group.examples.lastIndex, onClick = { index++ }) {
                            Text(stringResource(R.string.next))
                        }
                    }
                } else if (group != null) {
                    LazyColumn(state = section, contentPadding = PaddingValues(12.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        items(matches[category].orEmpty()) { i ->
                            Entry(stringResource(group.titles[i])) { index = i }
                        }
                    }
                } else {
                    OutlinedTextField(value = query, onValueChange = { query = it },
                        singleLine = true, shape = RoundedCornerShape(28.dp),
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 12.dp),
                        leadingIcon = { Icon(Icons.Default.Search, null) },
                        placeholder = { Text(stringResource(R.string.search)) })
                    LazyColumn(state = home, contentPadding = PaddingValues(12.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        if (matches.isEmpty()) item { Text(stringResource(R.string.empty)) }
                        items(matches.keys.toList()) { i ->
                            val n = matches.getValue(i).size
                            Entry(stringResource(catalog[i].title), pluralStringResource(R.plurals.examples, n, n)) {
                                category = i
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun Entry(title: String, subtitle: String? = null, open: () -> Unit) {
    Surface(shape = RoundedCornerShape(16.dp), color = MaterialTheme.colorScheme.surfaceContainer) {
        Row(Modifier.fillMaxWidth().clickable(onClick = open).heightIn(min = 62.dp)
            .padding(16.dp, 10.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(title, style = MaterialTheme.typography.titleMedium)
                if (subtitle != null) Text(subtitle, style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, null, tint = MaterialTheme.colorScheme.primary)
        }
    }
}
