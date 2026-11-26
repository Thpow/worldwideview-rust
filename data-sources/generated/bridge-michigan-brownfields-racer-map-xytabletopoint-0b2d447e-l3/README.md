# Bridge Michigan Brownfields — RACER Map XY Table To Point

WorldWideView Rust data-source package for `arcgis.0b2d447e43eb.l3`.

ArcGIS FeatureServer layer 'RACER_Map_XYTableToPoint' from 'Bridge Michigan Brownfields'. Data was obtained from Bridge Detroit in August 2023. D3 geocoded/spatialized the locations. Three datasets were included in this analysis: EGLE (Environment, Great Lakes, and Energy), NPL (National Priorities List), and RACER (Revitalizing Auto Communities Environmental Response Trust).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b2d447e43eb403fbf824d734b17fb49
- Service: https://services2.arcgis.com/HsXtOCMp1Nis1Ogr/arcgis/rest/services/Bridge_Michigan_Brownfields/FeatureServer
- Layer: `RACER_Map_XYTableToPoint` (`esriGeometryPoint`)
- Owner: `llyons_D3`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
