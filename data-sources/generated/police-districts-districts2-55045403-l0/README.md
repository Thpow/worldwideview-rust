# Police Districts — Districts2

WorldWideView Rust data-source package for `arcgis.55045403d514.l0`.

ArcGIS FeatureServer layer 'Districts2' from 'Police Districts'. This layer shows the new police Districts within the Prince William County boundary. This layer was modified to include boundary revisions for A10 and A18. 10/30/2018

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55045403d51445d2b99859636a33b445
- Service: https://services2.arcgis.com/0Q7l03Ls62VG0fy4/arcgis/rest/services/Districts2/FeatureServer
- Layer: `Districts2` (`esriGeometryPolygon`)
- Owner: `PrinceWilliamCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
