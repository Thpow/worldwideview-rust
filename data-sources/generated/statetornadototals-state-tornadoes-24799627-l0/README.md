# State Tornado Totals — State tornadoes

WorldWideView Rust data-source package for `arcgis.247996272866.l0`.

ArcGIS FeatureServer layer 'State_tornadoes' from 'StateTornadoTotals'. Tornado type totals per state for finding tornado alley

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2479962728664bc591dff56c860dae81
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/StateTornadoTotals/FeatureServer
- Layer: `State_tornadoes` (`esriGeometryPolygon`)
- Owner: `ThinkingSpatially`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
