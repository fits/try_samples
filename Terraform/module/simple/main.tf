terraform {}

module "m1" {
  source = "./modules/item"
  item_name = "abc123"
  env = "dev"
}

output "m1_result" {
  value = module.m1.result
}