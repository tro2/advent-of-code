import kotlin.math.absoluteValue

class Day9(fileName: String) : DayTemplate<Long>(fileName) {
    override fun part1(): Long {
        val points = parseInput()
        
        return points.maxOf { point ->
            points.maxOf { calcSq(it, point) }
        }
    }

    override fun part2(): Long {
        return 0L
    }
    
    fun parseInput(): List<Point> =
        data()
            .bufferedReader()
            .lineSequence()
            .map {
                val (a, b) = it.split(',').map(String::toInt)
                a to b
            }
            .toList()
}

fun calcSq(a: Point, b: Point): Long {
    val len = (a.first - b.first).absoluteValue + 1
    val width = (a.second - b.second).absoluteValue + 1
    return len.toLong() * width
}