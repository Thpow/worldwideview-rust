# Drought Watering Exemptions Layer - no fields view — Drought Exemptions 2026

WorldWideView Rust data-source package for `arcgis.a6b7b7fd30f0.l0`.

ArcGIS FeatureServer layer 'Drought_Exemptions_2026' from 'Drought Watering Exemptions Layer - no fields view '. Locations exempt from drought watering rules. Filter Map field value to "Y" to display only locations currently authorized for drought exemption. This is so other locations can be added easily by changing that value to "Y". 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a6b7b7fd30f04822be38826bb8b4d9e0
- Service: https://services.arcgis.com/czCXlxn6hYtK4vdg/arcgis/rest/services/Drought_Watering_Exemptions_Layer_-_no_fields_view_/FeatureServer
- Layer: `Drought_Exemptions_2026` (`esriGeometryPolygon`)
- Owner: `SRS@denverwater.org_DW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
