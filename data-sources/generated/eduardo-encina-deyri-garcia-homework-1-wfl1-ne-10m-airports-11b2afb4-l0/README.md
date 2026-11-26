# Eduardo Encina Deyri Garcia Homework 1 — ne 10m airports

WorldWideView Rust data-source package for `arcgis.11b2afb41268.l0`.

ArcGIS FeatureServer layer 'ne_10m_airports' from 'Eduardo Encina _ Deyri Garcia _ Homework 1_WFL1'. Airport Types Around the World with Province Outlines. There are different symbols that denote the differences between major (circle), mid (triangle), small (square), spaceport (star), and military (military base icon) airports. For airports that are a combination of size and military type, their shapes are filled in red. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=11b2afb41268451c9a5d34dd2a39ea1c
- Service: https://services1.arcgis.com/7uJv7I3kgh2y7Pe0/arcgis/rest/services/Eduardo_Encina___Deyri_Garcia___Homework_1_WFL1/FeatureServer
- Layer: `ne_10m_airports` (`esriGeometryPoint`)
- Owner: `ee347_yalemaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
