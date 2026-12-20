import { Controller } from "@hotwired/stimulus"

const dateFormat = new Intl.DateTimeFormat("en-US", {
  month: "short", day: "numeric", weekday: "short", hour: "2-digit", minute: "2-digit", hourCycle: "h23"
})

export default class extends Controller {
  static targets = [ "lot", "weight", "level", "temperature", "roastedAt", "needle", "yield", "stock", "degassedAt", "warning" ]
  static values = { min: Number, max: Number }

  connect() {
    this.update()
  }

  update() {
    const level = this.levelTargets.find((radio) => radio.checked)?.dataset
    const weight = this.weightTarget.valueAsNumber
    const temperature = this.temperatureTarget.valueAsNumber
    const stock = parseFloat(this.lotTarget.selectedOptions[0]?.dataset.stock)
    const left = stock - weight

    this.yieldTarget.textContent = level && weight > 0 ? kg(weight * (1 - level.loss)) : "–"
    this.stockTarget.textContent = weight > 0 && left >= 0 ? `${kg(stock)} → ${kg(left)}` : "–"
    this.degassedAtTarget.textContent = this.degassedAt(level)
    this.moveNeedle(temperature)
    this.warn(left, temperature, level)
  }

  degassedAt(level) {
    const date = new Date(this.roastedAtTarget.value)
    if (!level || isNaN(date)) return "–"

    date.setDate(date.getDate() + Number(level.days))
    return dateFormat.format(date)
  }

  moveNeedle(temperature) {
    this.needleTarget.hidden = isNaN(temperature)
    if (isNaN(temperature)) return

    const position = (temperature - this.minValue) / (this.maxValue - this.minValue)
    this.needleTarget.style.setProperty("--position", Math.min(Math.max(position, 0), 1))
    this.needleTarget.textContent = `${temperature}°C`
  }

  warn(left, temperature, level) {
    const warnings = []
    if (left < 0) warnings.push(`Stock is short by ${kg(-left)}.`)
    if (level && (temperature < Number(level.min) || temperature > Number(level.max))) {
      warnings.push(`Drop temperature is outside the ${level.name} range of ${level.min}–${level.max}°C.`)
    }

    this.warningTarget.textContent = warnings.join(" ")
    this.warningTarget.hidden = warnings.length === 0
  }
}

function kg(weight) {
  return `${weight.toLocaleString("en-US", { maximumFractionDigits: 3 })} kg`
}
