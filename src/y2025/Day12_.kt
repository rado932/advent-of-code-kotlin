import java.io.BufferedReader
import java.io.File
import java.io.InputStreamReader

private const val inputPrefix = "src/y2025/Day12"


fun main() {
    val input = File("${inputPrefix}.txt").readText()
    val parts = input.split("\n\n")

    val presents = parts.dropLast(1)
    val sizes = HashMap<Int, Int>()

    for (present in presents) {
        val lines = present.lines().filter { it.isNotEmpty() }
        if (lines.isEmpty()) continue

        // First line like "12:" -> name = 12
        val name = lines[0].dropLast(1).toInt()

        var size = 0
        for (line in lines.drop(1)) {
            for (ch in line) {
                if (ch == '#') size++
            }
        }
        sizes[name] = size
    }

    var ans = 0
    val regions = parts.lastOrNull().orEmpty()

    for (region in regions.lines().filter { it.isNotEmpty() }) {
        val (sz, nsStr) = region.split(": ", limit = 2)
        val (rStr, cStr) = sz.split("x", limit = 2)
        val r = rStr.toInt()
        val c = cStr.toInt()

        val ns = nsStr.trim().split(Regex("\\s+")).filter { it.isNotEmpty() }.map { it.toInt() }

        var totalPresentSize = 0
        for ((i, n) in ns.withIndex()) {
            totalPresentSize += n * (sizes[i] ?: 0)
        }

        val totalGridSize = r * c

        println("total_grid_size=$totalGridSize total_present_size=$totalPresentSize")

        if (totalPresentSize * 1.3 < totalGridSize) {
            ans += 1
        } else if (totalPresentSize > totalGridSize) {
            // pass
        } else {
            println("HARD total_grid_size=$totalGridSize total_present_size=$totalPresentSize")
        }
    }

    println(ans)
}
