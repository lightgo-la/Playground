import { Controller } from "@hotwired/stimulus"

export default class extends Controller {
  static targets = [ "method", "hint" ]
  static values = { ranges: Object }

  update() {
    const ranges = this.rangesValue[this.methodTarget.value]
    this.hintTargets.forEach((hint) => {
      hint.textContent = ranges ? `Recommended ${ranges[hint.dataset.attribute]}` : ""
    })
  }
}
