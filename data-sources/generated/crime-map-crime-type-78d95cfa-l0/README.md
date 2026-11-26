# Crime Map — Crime Type

WorldWideView Rust data-source package for `arcgis.78d95cfa0579.l0`.

ArcGIS FeatureServer layer 'Crime Type' from 'Crime_Map'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=78d95cfa057948f58b0f27db1f79cd5a
- Service: https://pubgis.ci.lubbock.tx.us/server/rest/services/Police/Crime_Map/FeatureServer
- Layer: `Crime Type` (`esriGeometryPoint`)
- Owner: `GISDS_CityofLubbock`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
