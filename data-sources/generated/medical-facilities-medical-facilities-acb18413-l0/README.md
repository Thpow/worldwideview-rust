# Medical Facilities (daniel.lovegrove UnivMB)

WorldWideView Rust data-source package for `arcgis.acb18413fe37.l0`.

ArcGIS FeatureServer layer 'Medical_Facilities' from 'Medical Facilities'. Geographic location data for medical facilities where students were sent for treatment from residential school in Canada.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=acb18413fe3740ae968be8696ddec473
- Service: https://services6.arcgis.com/HQUud09zgy3Asw9X/arcgis/rest/services/Medical_Facilities/FeatureServer
- Layer: `Medical_Facilities` (`esriGeometryPoint`)
- Owner: `daniel.lovegrove_UnivMB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
