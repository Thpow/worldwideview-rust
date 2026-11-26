# USGS Hawaii eruption layers - preliminary — Eruptive Vent Points

WorldWideView Rust data-source package for `arcgis.b2c93e6ede7c.l1`.

ArcGIS FeatureServer layer 'EruptiveVentPoints' from 'USGS Hawaii eruption layers - preliminary'. U.S. Geological Survey Hawaiian Volcano Observatory eruption layers depicting recent volcanic activity in Hawaii.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2c93e6ede7c44f283cf0975efa410d0
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/USGS_Hawaii_eruption_layers/FeatureServer
- Layer: `EruptiveVentPoints` (`esriGeometryPoint`)
- Owner: `mzoeller@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
