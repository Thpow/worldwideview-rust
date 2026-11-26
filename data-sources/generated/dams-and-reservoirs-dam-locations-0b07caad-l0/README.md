# Dams and Reservoirs — Dam locations

WorldWideView Rust data-source package for `arcgis.0b07caad2fc3.l0`.

ArcGIS FeatureServer layer 'Dam locations' from 'Dams and Reservoirs'. A dam holds water for later use, irrigation, navigation, hydroelectricity, flood control, fishing, and recreation. Explore dams worldwide with this 2024 dataset from Global Dam Watch.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b07caad2fc342b48d2cfdfed74d94cc
- Service: https://services8.arcgis.com/oTalEaSXAuyNT7xf/arcgis/rest/services/GDW_v1_epsilon_gdb/FeatureServer
- Layer: `Dam locations` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
