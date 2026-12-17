import Timer.time
import java.io.File

private const val inputPrefix = "src/y2025/Day12"

fun main() {

    data class Shape(val arr: List<ByteArray>) {
        val occupied = arr.sumOf { it.count { it == 1.toByte() } }
    }

    data class Region(val w: Int, val h: Int, val needToFit: List<Int>) {
        val grid = List(w) { ByteArray(h) }
        val size = grid.size * grid[0].size
    }

    val pattern = "(?<x>\\d+)\\s*x\\s*(?<y>\\d+)\\s*:\\s*(?<z>.*)".toRegex()

    fun read(input: List<String>): Pair<List<Shape>, List<Region>> {
        val shapes = mutableListOf<Shape>()
        var regions: List<Region>

        var _input = input
        while (true) {
            var endIndex = _input.indexOfFirst { it.isEmpty() }
            if (endIndex == -1) endIndex = _input.size

            val element = _input.subList(0, endIndex)
            if (element.size == 4) {
                val arr = (1..3).map { element[it].map { if (it == '#') 1.toByte() else 0.toByte() }.toByteArray() }
                shapes += Shape(arr)
            }

            if (endIndex == _input.size) {
                regions = element.map {
                    val match = pattern.matchEntire(it)
                    val (x, y, z) = match!!.destructured
                    Region(x.toInt(), y.toInt(), z.split(" ").map { it.toInt() })
                }
                break
            }

            _input = _input.subList(endIndex + 1, _input.size)
        }

        return shapes to regions
    }

    fun part1(input: List<String>): Int {
        val (shapes, regions) = read(input)

        return regions.count { region ->
            // All presents are 3x3, if they can fit in cleanly, it works.
            region.size/9 >= region.needToFit.sum()
        }
    }

    val testInput = File("${inputPrefix}_test.txt").readLines()

    val input = File("$inputPrefix.txt").readLines()

    // 17.317250ms
//    val testAnswerPart1 = part1(testInput)
//    check(testAnswerPart1 == 2, { "part 1 failed: $testAnswerPart1" })
    time { println(part1(input)) } // 492

}
