class RoastingBatchesController < ApplicationController
  PER_PAGE = 50

  before_action :set_available_lots, only: %i[ new create ]

  def index
    batches = RoastingBatch.includes(:green_bean_lot)
    @page = params[:page].to_s.to_i.clamp(1, 100_000)
    @resting_batches = batches.degassing.order(:degassed_at, :id).load

    ready = batches.degassed.order(degassed_at: :desc, id: :desc)
    ready = ready.offset((@page - 1) * PER_PAGE).limit(PER_PAGE + 1).to_a
    @ready_batches = ready.first(PER_PAGE)
    @older = ready.size > PER_PAGE
  end

  def new
    @form = RoastingForm.new(green_bean_lot_id: params[:green_bean_lot_id], roasted_at: Time.current)
  end

  def create
    @form = RoastingForm.new(form_params)

    if @form.save
      redirect_to roasting_batches_path, notice: "Recorded a roast of #{@form.green_bean_lot.origin_name}."
    else
      render :new, status: :unprocessable_content
    end
  end

  private

  def set_available_lots
    @lots = GreenBeanLot.where("remaining_weight_kg > 0").order(:origin_name, :id).load
  end

  def form_params
    params.expect(roasting_form: %i[
      green_bean_lot_id target_weight_kg roast_level drop_temp_celsius development_time_ratio roasted_at
    ])
  end
end
