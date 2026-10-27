output "result" {
  value = {
    id: terraform_data.item.id, 
    output: terraform_data.item.output
  }
}