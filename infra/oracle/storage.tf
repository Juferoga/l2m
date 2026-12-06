data "oci_objectstorage_namespace" "ns" {
  compartment_id = var.compartment_ocid
}

resource "oci_objectstorage_bucket" "backups" {
  compartment_id = var.compartment_ocid
  namespace      = data.oci_objectstorage_namespace.ns.namespace
  name           = var.bucket_name
  access_type    = "NoPublicAccess"
  storage_tier   = "Standard"
  versioning     = "Disabled"
  auto_tiering   = "Disabled"
}

resource "oci_identity_policy" "objectstorage_lifecycle" {
  compartment_id = var.compartment_ocid
  name           = "${var.name_prefix}-objectstorage-lifecycle"
  description    = "Permite al servicio Object Storage aplicar el ciclo de vida del bucket"
  statements = [
    "Allow service objectstorage-${var.region} to manage object-family in compartment id ${var.compartment_ocid}",
  ]
}

resource "oci_objectstorage_object_lifecycle_policy" "backups" {
  namespace = data.oci_objectstorage_namespace.ns.namespace
  bucket    = oci_objectstorage_bucket.backups.name

  rules {
    name        = "backups-expiran"
    action      = "DELETE"
    is_enabled  = true
    target      = "objects"
    time_amount = var.backups_retention_in_days
    time_unit   = "DAYS"

    object_name_filter {
      inclusion_prefixes = ["backups/"]
    }
  }

  rules {
    name        = "zips-expiran"
    action      = "DELETE"
    is_enabled  = true
    target      = "objects"
    time_amount = var.zips_retention_in_days
    time_unit   = "DAYS"

    object_name_filter {
      inclusion_prefixes = ["zips/"]
    }
  }

  rules {
    name        = "subidas-incompletas"
    action      = "ABORT"
    is_enabled  = true
    target      = "multipart-uploads"
    time_amount = 3
    time_unit   = "DAYS"
  }

  depends_on = [oci_identity_policy.objectstorage_lifecycle]
}

resource "oci_identity_dynamic_group" "app" {
  compartment_id = var.tenancy_ocid
  name           = "${var.name_prefix}-vm"
  description    = "VM de la kata Legacy2Modern"
  matching_rule  = "instance.id = '${oci_core_instance.app.id}'"
}

resource "oci_identity_policy" "app_bucket" {
  compartment_id = var.compartment_ocid
  name           = "${var.name_prefix}-vm-bucket"
  description    = "La VM escribe y lee objetos de su bucket sin llaves de API"
  statements = [
    "Allow dynamic-group ${oci_identity_dynamic_group.app.name} to manage objects in compartment id ${var.compartment_ocid} where target.bucket.name = '${oci_objectstorage_bucket.backups.name}'",
    "Allow dynamic-group ${oci_identity_dynamic_group.app.name} to read buckets in compartment id ${var.compartment_ocid} where target.bucket.name = '${oci_objectstorage_bucket.backups.name}'",
  ]
}
