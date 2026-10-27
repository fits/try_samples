resource "terraform_data" "item" {
  input = "${var.item_name}_${var.env}"
}