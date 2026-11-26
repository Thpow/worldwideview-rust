# Alpine County Evacuations — EvacState

WorldWideView Rust data-source package for `arcgis.402f900feef5.l0`.

ArcGIS FeatureServer layer 'EvacState' from 'AlpineCountyEvacuations'. Evacuation Status

- ArcGIS item: https://www.arcgis.com/home/item.html?id=402f900feef547709898b8ef8888db7e
- Service: https://services1.arcgis.com/9z9tEfqo0TExR9C8/arcgis/rest/services/AlpineCountyEvacuations/FeatureServer
- Layer: `EvacState` (`esriGeometryPolygon`)
- Owner: `GIS_AlpineCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
