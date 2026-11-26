# Coral Gables 311Map — Address Points

WorldWideView Rust data-source package for `arcgis.fb88d643e409.l1`.

ArcGIS FeatureServer layer 'Address Points' from 'Coral Gables_311Map_WFL1'. This map is being created to be used for test it on the 311 App

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb88d643e409464bb3f95a81920d1f90
- Service: https://services1.arcgis.com/ug7Y0GY6kYE0tf0p/arcgis/rest/services/Coral_Gables_311Map_WFL1/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `aarias1@coralgables.com_cggis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
