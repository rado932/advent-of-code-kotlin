import Timer.time
import java.io.File

private const val inputPrefix = "src/y2025/Day10"

fun main() {

    data class Machine(
        val lightPattern: ByteArray,
        val operations: List<ShortArray>,
        val joltages: ShortArray
    )

    fun Boolean.toByte() = if (this) 1.toByte() else 0.toByte()

    fun ByteArray.toggle(byteIndex: Int) {
        set(byteIndex, (get(byteIndex).toInt() xor 1).toByte())
    }

    fun ByteArray.toggle(operation: ShortArray): ByteArray {
        return copyOf().apply {
            operation.forEach { toggle(it.toInt()) }
        }
    }

    val regex = "\\[([^\\]]+)\\]|\\(([^)]+)\\)|\\{([^}]+)\\}".toRegex()

    fun read(input: List<String>): List<Machine> = input.map { line ->
        var lightPattern: ByteArray = byteArrayOf()
        val operations = mutableListOf<ShortArray>()
        var joltages: List<Short> = emptyList()
        regex.findAll(line).forEach { match ->
            match.groups[1]?.let { lightPattern = it.value.map { (it == '#').toByte() }.toByteArray() }
            match.groups[2]?.let { operations.add(it.value.split(",").map { it.trim().toShort() }.toShortArray()) }
            match.groups[3]?.let { joltages = it.value.split(",").map { it.trim().toShort() } }
        }
        Machine(lightPattern, operations, joltages.toShortArray())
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

    class JoltageState(val values: ShortArray) : Comparable<JoltageState> {

        fun increaseJoltage(operation: ShortArray): JoltageState {
            val copy = values.copyOf()
            operation.forEach { idx -> copy[idx.toInt()]++ }
            return JoltageState(copy)
        }

        override fun compareTo(other: JoltageState): Int {
            for (i in values.indices) {
                if (values[i] > other.values[i]) return 1
            }
            return 0
        }

        override fun equals(other: Any?): Boolean =
            other is JoltageState && values.contentEquals(other.values)

        override fun hashCode(): Int = values.contentHashCode()
    }

    fun part2(input: List<String>): Int {
        val machines = read(input).take(10)

        return machines.sumOf { machine ->
            var n = 0
            val target = JoltageState(machine.joltages)

            val joltage = JoltageState(ShortArray(machine.joltages.size) { 0 })
            var joltages = mutableSetOf(joltage)
            var newJoltages = mutableSetOf<JoltageState>()

            while (target !in joltages) {
                n += 1
                newJoltages.clear()

                for (operationIndex in machine.operations.indices) {
                    for (state in joltages) {
                        val newValue = state.increaseJoltage(machine.operations[operationIndex])

                        if (newValue <= target) {
                            newJoltages.add(newValue)
                        }
                    }
                }

                val tmp = joltages
                joltages = newJoltages
                newJoltages = tmp
            }
            n
        }
    }

    val testInput = File("${inputPrefix}_test.txt").readLines()

    val input = File("$inputPrefix.txt").readLines()

    // 1.434055833s
    val testAnswerPart1 = part1(testInput)
    check(testAnswerPart1 == 7, { "part 1 failed: $testAnswerPart1" })
    time { println(part1(input)) } // 491

    // ???
    val testAnswerPart2 = part2(testInput)
    check(testAnswerPart2 == 33, { "part 2 test failed: $testAnswerPart2" })
    println("part 2 test passed")
//    time { println(part2(input)) } // ???
}
