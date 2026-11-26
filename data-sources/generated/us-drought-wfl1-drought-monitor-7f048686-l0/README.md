# US Drought — Drought Monitor

WorldWideView Rust data-source package for `arcgis.7f048686e209.l0`.

ArcGIS FeatureServer layer 'Drought Monitor' from 'US Drought_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f048686e2094f97a08a852bb184791d
- Service: https://services2.arcgis.com/I9cUOJUZvdGAJncI/arcgis/rest/services/US_Drought_WFL1/FeatureServer
- Layer: `Drought Monitor` (`esriGeometryPolygon`)
- Owner: `ckaiser7_gtmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
