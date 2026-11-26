# Seattle Police Department Precinct & MCPP Boundaries — MCPP

WorldWideView Rust data-source package for `arcgis.60fc4fd0836c.l0`.

ArcGIS FeatureServer layer 'MCPP' from 'Seattle Police Department Precinct & MCPP Boundaries'. Seattle Police Department precincts and MCPP as of 2019

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60fc4fd0836c4259b5d607aa266edf6c
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/SPD_Boundaries/FeatureServer
- Layer: `MCPP` (`esriGeometryPolygon`)
- Owner: `SPDGIS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
