# National LIDAR Programme Metadata — Ground Truth Points

WorldWideView Rust data-source package for `arcgis.c290939bc93d.l1`.

ArcGIS FeatureServer layer 'Ground Truth Points' from 'National LIDAR Programme Metadata'. The National LIDAR Programme Metadata Feature Layer contains the feature classes and tables that describe for each survey when it was captured and how the survey compares against an independent ground control.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c290939bc93d4cfab812fab87fa9ff22
- Service: https://services1.arcgis.com/JZM7qJpmv7vJ0Hzx/arcgis/rest/services/National_LIDAR_Programme_Metadata/FeatureServer
- Layer: `Ground Truth Points` (`esriGeometryPoint`)
- Owner: `ea.geomatics.admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
