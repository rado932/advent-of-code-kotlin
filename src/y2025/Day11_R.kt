import Timer.time
import java.io.File

private const val inputPrefix = "src/y2025/Day11"

fun main() {

    val pattern = """^(\w+):\s+(.+)$""".toRegex()

    fun read(input: List<String>): Map<String, List<String>> {
        return input.mapNotNull { line ->
            val match = pattern.matchEntire(line) ?: return@mapNotNull null
            val (prefix, valuesString) = match.destructured
            prefix to valuesString.split(Regex("\\s+"))
        }.toMap()
    }

    fun recurseThroughNodes(nodes: Map<String, List<String>>,
                            knownPaths: MutableMap<String, Long>,
                            target: String,
                            current: String,
                            mustVisit: List<String>): Long {
        if (current == target) return if (mustVisit.isEmpty()) 1 else 0
        if (knownPaths[current + mustVisit] != null) return knownPaths[current + mustVisit]!!

        val next = nodes[current]!!
        val pathLength = next.fold(0L) { acc, s ->
            acc + recurseThroughNodes(nodes, knownPaths, target,s, mustVisit - s)
        }
        knownPaths[current + mustVisit] = pathLength
        return pathLength
    }

    fun part1(input: List<String>): Long {
        val nodes = read(input)

        val start = "you"
        val end = "out"

        val knownPaths = mutableMapOf<String, Long>()
        return recurseThroughNodes(nodes, knownPaths,end, start, emptyList())
    }

    fun part2(input: List<String>): Long {
        val nodes = read(input)

        val start = "svr"
        val mustVisit = listOf("fft", "dac")
        val end = "out"

        val knownPaths = mutableMapOf<String, Long>()
        return recurseThroughNodes(nodes, knownPaths,end, start, mustVisit)
    }

    val testInput = File("${inputPrefix}_test.txt").readLines()

    val testInput2 = File("${inputPrefix}_test_2.txt").readLines()

    val input = File("$inputPrefix.txt").readLines()

    // 5.905500ms
    val testAnswerPart1 = part1(testInput)
    check(testAnswerPart1 == 5L, { "part 1 failed: $testAnswerPart1" })
    time { println(part1(input)) } // 585

    // 4.829500ms
    val testAnswerPart2 = part2(testInput2)
    check(testAnswerPart2 == 2L, { "part 2 failed: $testAnswerPart2" })
    println("part 2 test passed")
    time { println(part2(input)) } // 349322478796032
}
