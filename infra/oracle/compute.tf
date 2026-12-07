data "oci_identity_availability_domains" "ad" {
  compartment_id = var.compartment_ocid
}

data "oci_core_images" "oracle_linux_arm64" {
  compartment_id           = var.compartment_ocid
  operating_system         = "Oracle Linux"
  operating_system_version = "9"
  shape                    = "VM.Standard.A1.Flex"
  sort_by                  = "TIMECREATED"
  sort_order               = "DESC"
}

locals {
  availability_domain       = data.oci_identity_availability_domains.ad.availability_domains[var.availability_domain_index].name
  mysql_availability_domain = data.oci_identity_availability_domains.ad.availability_domains[coalesce(var.mysql_availability_domain_index, var.availability_domain_index)].name

  cloud_init = templatefile("${path.module}/cloud-init.yaml", {
    repo_url             = var.repo_url
    repo_ref             = var.repo_ref
    migrador_host        = var.migrador_host
    acme_email           = var.acme_email
    image_version        = var.image_version
    use_heatwave         = var.use_heatwave
    mysql_host           = var.use_heatwave ? oci_mysql_mysql_db_system.heatwave[0].ip_address : ""
    mysql_admin_username = var.mysql_admin_username
    mysql_admin_password = var.mysql_admin_password == null ? "" : var.mysql_admin_password
    bucket_name          = oci_objectstorage_bucket.backups.name
    bucket_namespace     = data.oci_objectstorage_namespace.ns.namespace
  })
}

resource "oci_core_instance" "app" {
  compartment_id      = var.compartment_ocid
  availability_domain = local.availability_domain
  display_name        = "${var.name_prefix}-app"
  shape               = "VM.Standard.A1.Flex"

  shape_config {
    ocpus         = var.ocpus
    memory_in_gbs = var.memory_in_gbs
  }

  create_vnic_details {
    subnet_id        = oci_core_subnet.public.id
    display_name     = "${var.name_prefix}-vnic"
    assign_public_ip = false
    nsg_ids          = [oci_core_network_security_group.vm.id]
  }

  source_details {
    source_type             = "image"
    source_id               = data.oci_core_images.oracle_linux_arm64.images[0].id
    boot_volume_size_in_gbs = var.boot_volume_size_in_gbs
  }

  metadata = {
    ssh_authorized_keys = var.ssh_public_key
    user_data           = base64encode(local.cloud_init)
  }

  agent_config {
    plugins_config {
      name          = "Bastion"
      desired_state = "ENABLED"
    }
  }

  lifecycle {
    precondition {
      condition     = !var.use_heatwave || var.mysql_admin_password != null
      error_message = "Con use_heatwave = true hay que definir mysql_admin_password."
    }
    ignore_changes = [
      source_details[0].source_id,
      metadata["user_data"],
    ]
  }
}

data "oci_core_vnic_attachments" "app" {
  compartment_id = var.compartment_ocid
  instance_id    = oci_core_instance.app.id
}

data "oci_core_private_ips" "app" {
  vnic_id = data.oci_core_vnic_attachments.app.vnic_attachments[0].vnic_id
}

resource "oci_core_public_ip" "app" {
  compartment_id = var.compartment_ocid
  lifetime       = "RESERVED"
  display_name   = "${var.name_prefix}-ip"
  private_ip_id  = data.oci_core_private_ips.app.private_ips[0].id
}
