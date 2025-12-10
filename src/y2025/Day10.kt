import Timer.time
import jdk.javadoc.internal.doclets.formats.html.markup.HtmlStyle
import java.io.File

private const val inputPrefix = "src/y2025/Day10"

fun main() {

    data class Machine(
        val lightPattern: ByteArray,
        val operations: List<List<Int>>,
        val joltages: List<Int>
    )

    fun Boolean.toByte() = if (this) 1.toByte() else 0.toByte()

    fun ByteArray.toggle(byteIndex: Int) {
        set(byteIndex, (get(byteIndex).toInt() xor 1).toByte())
    }

    fun ByteArray.toggle(operation: List<Int>): ByteArray {
        return copyOf().apply {
            operation.forEach { toggle(it) }
        }
    }

    val regex = "\\[([^\\]]+)\\]|\\(([^)]+)\\)|\\{([^}]+)\\}".toRegex()

    fun read(input: List<String>): List<Machine> = input.map { line ->
        var lightPattern: ByteArray = byteArrayOf()
        val operations = mutableListOf<List<Int>>()
        var joltages: List<Int> = emptyList()
        regex.findAll(line).forEach { match ->
            match.groups[1]?.let { lightPattern = it.value.map { (it == '#').toByte() }.toByteArray() }
            match.groups[2]?.let { operations.add(it.value.split(",").map { it.trim().toInt() }) }
            match.groups[3]?.let { joltages = it.value.split(",").map { it.trim().toInt() } }
        }
        Machine(lightPattern, operations, joltages)
    }

    fun part1(input: List<String>): Int {
        val machines = read(input)

        return machines.sumOf { machine ->
            var n = 0
            val light = ByteArray(machine.lightPattern.size) { 0.toByte() }
            var lights = listOf(light)

            while (lights.none { it.contentEquals(machine.lightPattern) }) {
                n += 1
                val newLights = mutableListOf<ByteArray>()
                for (operationIndex in machine.operations.indices) {
                    newLights += lights.map { value ->
                        value.toggle(machine.operations[operationIndex])
                    }
                }
                lights = newLights
            }
            n
        }
    }


    fun part2(input: List<String>): Long {
        return 0L
    }

    val testInput = File("${inputPrefix}_test.txt").readLines()

    val input = File("$inputPrefix.txt").readLines()

    // 1.434055833s
    val testAnswerPart1 = part1(testInput)
    check(testAnswerPart1 == 7, { "part 1 failed: $testAnswerPart1" })
    time { println(part1(input)) } // 491

//    // 35m 38.793498750s
//    val testAnswerPart2 = part2(testInput)
//    check(testAnswerPart2 == 24L, { "part 2 failed: $testAnswerPart2" })
//    time { println(part2(input)) } // 1516172795
}
