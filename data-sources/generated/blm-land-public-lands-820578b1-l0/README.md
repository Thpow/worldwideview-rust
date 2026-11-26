# BLM land — Public Lands

WorldWideView Rust data-source package for `arcgis.820578b12e71.l0`.

ArcGIS FeatureServer layer 'Public Lands' from 'BLM_land'. The intended use of this data include spatial analysis, planning, maintenance, interpretation, and cartographic products.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=820578b12e714b568d8605a82d468ad8
- Service: https://services1.arcgis.com/FyZuN5cCe7TGuxAO/arcgis/rest/services/BLM_land/FeatureServer
- Layer: `Public Lands` (`esriGeometryPolygon`)
- Owner: `mreyes_Jeromecounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
