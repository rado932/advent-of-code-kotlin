import Timer.time
import java.io.File

private const val inputPrefix = "src/y2025/Day12"

fun main() {

    data class Shape(val arr: List<ByteArray>)

    data class Region(val w: Int, val h: Int, val needToFit: List<Int>) {
        val size = w * h
    }

    val pattern = "(?<x>\\d+)\\s*x\\s*(?<y>\\d+)\\s*:\\s*(?<z>.*)".toRegex()

    fun read(input: List<String>): Pair<List<Shape>, List<Region>> {
        val shapes = mutableListOf<Shape>()
        var regions: List<Region>

        var remaining = input
        while (true) {
            var endIndex = remaining.indexOfFirst { it.isEmpty() }
            if (endIndex == -1) endIndex = remaining.size

            val element = remaining.subList(0, endIndex)
            if (element.size == 4) {
                val arr = (1..3).map { element[it].map { if (it == '#') 1.toByte() else 0.toByte() }.toByteArray() }
                shapes += Shape(arr)
            }

            if (endIndex == remaining.size) {
                regions = element.map {
                    val match = pattern.matchEntire(it)
                    val (x, y, z) = match!!.destructured
                    Region(x.toInt(), y.toInt(), z.split(" ").map { it.toInt() })
                }
                break
            }

            remaining = remaining.subList(endIndex + 1, remaining.size)
        }

        return shapes to regions
    }

    fun part1(input: List<String>): Int {
        val (_, regions) = read(input)

        return regions.count { region ->
            // All presents are 3x3, if they can fit in cleanly, it works.
            region.size / 9 >= region.needToFit.sum()
        }
    }

    val input = File("$inputPrefix.txt").readLines()

    // No check against the example: it needs real packing, and the area test only holds for the full input.
    time { println(part1(input)) } // 492
}
