class GreenBeanLotsController < ApplicationController
  before_action :set_lot, only: %i[ edit update destroy ]

  def index
    @lots = GreenBeanLot.order(:origin_name, :id).load
  end

  def new
    @lot = GreenBeanLot.new
  end

  def create
    @lot = GreenBeanLot.new(lot_params)

    if @lot.save
      redirect_to green_bean_lots_path, notice: "Added #{@lot.origin_name}."
    else
      render :new, status: :unprocessable_content
    end
  end

  def edit
  end

  def update
    if @lot.update(lot_params)
      redirect_to green_bean_lots_path, notice: "Saved #{@lot.origin_name}."
    else
      render :edit, status: :unprocessable_content
    end
  rescue ActiveRecord::StaleObjectError
    @lot.reload
    flash.now[:alert] = "These values changed while you were editing. Check the latest values below and save again."
    render :edit, status: :conflict
  end

  def destroy
    if @lot.destroy
      redirect_to green_bean_lots_path, notice: "Deleted #{@lot.origin_name}.", status: :see_other
    else
      redirect_to green_bean_lots_path, alert: "Green beans with recorded roasts cannot be deleted.", status: :see_other
    end
  end

  private

  def set_lot
    @lot = GreenBeanLot.find(params.expect(:id))
  end

  def lot_params
    params.expect(green_bean_lot: %i[ origin_name remaining_weight_kg cupping_score lock_version ])
  end
end
