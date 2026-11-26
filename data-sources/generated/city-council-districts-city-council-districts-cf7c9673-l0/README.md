# City Council Districts

WorldWideView Rust data-source package for `arcgis.cf7c9673538c.l0`.

ArcGIS FeatureServer layer 'City Council Districts' from 'City Council Districts'. The City Council Districts of New York City clipped to the shoreline at mean high tide. The City Council Districts are the result of the recent redistricting process, which takes place every ten years to reflect population changes reported in the 2000 Census. These geographies were redrawn by the New York City Council Redistricting Commission.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf7c9673538c4995a317fc29008286d5
- Service: https://services.arcgis.com/wmZOI9vyUBq1zTZx/arcgis/rest/services/City_Council_Districts/FeatureServer
- Layer: `City Council Districts` (`esriGeometryPolygon`)
- Owner: `pdrew2_NYCDOT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
