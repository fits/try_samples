terraform {
  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "6.71.0"
    }
  }
}

provider "aws" {}

resource "aws_s3_bucket" "a1" {
  bucket = "a1-bucket"
}

# resource "aws_s3_bucket" "b2" {
#   bucket = "b2-bucket"
# }

resource "aws_s3_bucket" "c3" {
  bucket = "c3-bucket"
}

removed {
  from = aws_s3_bucket.b2

  lifecycle {
    destroy = false
  }
}