# rivergauge — Live River Gauge ITM point

WorldWideView Rust data-source package for `arcgis.ff95bc1b2675.l0`.

ArcGIS FeatureServer layer 'LiveRiverGaugeITM_point' from 'rivergauge'. River Gauge Locations from waterlevels.ie. Data from gaugemap.co.uk

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff95bc1b26754d4382bce7577275f14f
- Service: https://services2.arcgis.com/WRtfelnPg3R7bCEW/arcgis/rest/services/rivergauge/FeatureServer
- Layer: `LiveRiverGaugeITM_point` (`esriGeometryPoint`)
- Owner: `DonegalGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
