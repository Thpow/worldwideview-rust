# Montana COVID-19 Community Levels — COVID Community Levels

WorldWideView Rust data-source package for `arcgis.80005eedcc03.l0`.

ArcGIS FeatureServer layer 'COVID_CommunityLevels' from 'Montana COVID-19 Community Levels'. CDC.gov provided COVID-19 Community Levels by Montana County. NO LONGER UPDATED AFTER 5/5/2023

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80005eedcc034f39a4ea59031e7e31b6
- Service: https://services.arcgis.com/qnjIrwR8z5Izc0ij/arcgis/rest/services/COVID_Community_Levels_Production_view/FeatureServer
- Layer: `COVID_CommunityLevels` (`esriGeometryPolygon`)
- Owner: `MT_COVID19GISResponse`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
