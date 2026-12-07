resource "oci_bastion_bastion" "main" {
  compartment_id               = var.compartment_ocid
  bastion_type                 = "STANDARD"
  name                         = "${var.name_prefix}bastion"
  target_subnet_id             = oci_core_subnet.private.id
  client_cidr_block_allow_list = var.bastion_client_cidr_allow_list
  max_session_ttl_in_seconds   = var.bastion_max_session_ttl_in_seconds
}
