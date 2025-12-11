import Timer.time
import java.io.File
import java.util.PriorityQueue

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

    data class Path(val next: String, val soFar: Set<String>): Comparable<Path> {
        override fun compareTo(other: Path): Int {
            return this.soFar.size.compareTo(other.soFar.size)
        }
    }

    fun Path.moveOn(next: String) = Path(next, this.soFar + this.next)

    fun part1(input: List<String>): Int {
        val entries = read(input)

        val maxDistance = entries.size + 1

        val leads = PriorityQueue<Path>()
        val start = "you"
        entries[start]?.forEach {
            leads.add(Path(it, setOf(start)))
        }

        val valid = mutableListOf<Set<String>>()
        val destination = "out"
        while (leads.isNotEmpty()) {
            val path = leads.poll()
            if (path.next == destination) {
                valid.add(path.soFar)
            }
            else if (path.soFar.size < maxDistance) {
                entries[path.next]?.forEach { next -> leads.add(path.moveOn(next)) }
            }
        }
        return valid.size
    }

    fun part2(input: List<String>): Int {
        val entries = read(input)

        val maxDistance = entries.size + 1

        val leads = PriorityQueue<Path>()
        val start = "svr"
        entries[start]?.forEach {
            leads.add(Path(it, setOf(start)))
        }

        val valid = mutableListOf<Set<String>>()
        val destination = "out"
        while (leads.isNotEmpty()) {
            val path = leads.poll()
            if (path.next == destination) {
                valid.add(path.soFar)
            }
            else if (path.next !in path.soFar && path.soFar.size < maxDistance) {
                entries[path.next]?.forEach { next -> leads.add(path.moveOn(next)) }
            }
        }

        return valid.count { "fft" in it && "dac" in it }
    }

    val testInput = File("${inputPrefix}_test.txt").readLines()
    val testInput2 = File("${inputPrefix}_test_2.txt").readLines()

    val input = File("$inputPrefix.txt").readLines()

    // 9.398417ms
    val testAnswerPart1 = part1(testInput)
    check(testAnswerPart1 == 5, { "part 1 failed: $testAnswerPart1" })
    time { println(part1(input)) } // 585

    //
    val testAnswerPart2 = part2(testInput2)
    check(testAnswerPart2 == 2, { "part 2 failed: $testAnswerPart2" })
    time { println(part2(input)) } // ???
}
