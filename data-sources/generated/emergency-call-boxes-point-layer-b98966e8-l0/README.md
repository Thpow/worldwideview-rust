# Emergency Call Boxes — Point layer (eocgisfc)

WorldWideView Rust data-source package for `arcgis.b98966e8d4da.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'Emergency Call Boxes'. Emergency Call Box locations for the PSPS Emergency Event Oct 10, 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b98966e8d4da438b8956343f90fc4247
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Call_Boxes/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `eocgisfc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
