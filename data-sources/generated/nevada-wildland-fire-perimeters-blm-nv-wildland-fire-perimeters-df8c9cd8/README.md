# Nevada Wildland Fire Perimeters — BLM NV Wildland Fire Perimeters

WorldWideView Rust data-source package for `arcgis.df8c9cd884d9.l0`.

ArcGIS FeatureServer layer 'BLM NV Wildland Fire Perimeters' from 'Nevada Wildland Fire Perimeters'. Historic fire perimeters within Nevada. Managed by the BLM Nevada, Fire and Aviation program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df8c9cd884d94e83a493534cb18ca799
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/BLM_NV_Wildland_Fire_Perimeters/FeatureServer
- Layer: `BLM NV Wildland Fire Perimeters` (`esriGeometryPolygon`)
- Owner: `NVFireInfo_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
