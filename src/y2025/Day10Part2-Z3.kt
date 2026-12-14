import Timer.time
import com.microsoft.z3.ArithExpr
import com.microsoft.z3.Context
import com.microsoft.z3.IntExpr
import com.microsoft.z3.IntNum
import com.microsoft.z3.Status
import java.io.File

private const val inputPrefix = "src/y2025/Day10"

fun main() {

    data class Machine(val operations: List<IntArray>, val joltages: List<Int>)

    val regex = "\\[([^\\]]+)\\]|\\(([^)]+)\\)|\\{([^}]+)\\}".toRegex()

    fun read(input: List<String>): List<Machine> = input.map { line ->
        val operations = mutableListOf<List<Int>>()
        var joltages: List<Int> = emptyList()
        regex.findAll(line).forEach { match ->
            match.groups[2]?.let { operations.add(it.value.split(",").map { it.trim().toInt() }.toList()) }
            match.groups[3]?.let { joltages = it.value.split(",").map { it.trim().toInt() } }
        }

        val frequency = operations
            .flatten()
            .groupingBy { it }
            .eachCount()
        operations.sortByDescending { op ->
            val priority = op.sumOf { (frequency[it] ?: 1) - 1 }
            priority
        }
        val sortedOperationArrays = operations.map { it.toIntArray() }

        Machine(sortedOperationArrays, joltages)
    }

    fun part2(input: List<String>): Int = Context(mapOf()).use { ctx ->
        read(input).sumOf { machine ->
            val variables = machine.operations.map { ctx.mkIntConst("O$it") as IntExpr }
            val optimize = ctx.mkOptimize()

            variables.forEach { optimize.Add(ctx.mkGe(it, ctx.mkInt(0))) }

            for (i in machine.joltages.indices) {
                val terms = mutableListOf<ArithExpr<*>>()
                for (j in 0 until machine.operations.size) {
                    if (machine.operations[j].contains(i)) {
                        terms.add(variables[j] as ArithExpr<*>)
                    }
                }

                val sumTerms: ArithExpr<*> = if (terms.isEmpty()) ctx.mkInt(0) else ctx.mkAdd(*terms.toTypedArray())

                optimize.Add(ctx.mkEq(sumTerms, ctx.mkInt(machine.joltages[i])))
            }

            // Minimize sum of all operations
            val sumV: ArithExpr<*> = ctx.mkAdd(*variables.map { it as ArithExpr<*> }.toTypedArray())
            optimize.MkMinimize(sumV)

            // Checks the status is Ok
            val status = optimize.Check()
            require(status == Status.SATISFIABLE) { "Z3 could not find a solution: $status" }

            // Gets the time each operation was called
            variables.sumOf { (optimize.model.eval(it, false) as IntNum).int }
        }
    }

    val testInput = File("${inputPrefix}_test.txt").readLines()

    val input = File("$inputPrefix.txt").readLines()

    // 174.551417ms
    val testAnswerPart2 = part2(testInput)
    check(testAnswerPart2 == 33, { "part 2 test failed: $testAnswerPart2" })
    println("part 2 test passed")
    time { println(part2(input)) } // 20617
}
