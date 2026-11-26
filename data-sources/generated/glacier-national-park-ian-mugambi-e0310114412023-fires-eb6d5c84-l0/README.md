# Fires (kathuri.mugambi23 iggres)

WorldWideView Rust data-source package for `arcgis.eb6d5c84705a.l0`.

ArcGIS FeatureServer layer 'Fires' from 'Glacier National Park Ian Mugambi E0310114412023'. In the summer of 2015, wildfires raged through Glacier National Park in Montana. Following fires such as these, it is critical for Forest Management Services to measure the burn scars, as they will serve as a baseline to monitor forest regeneration.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb6d5c84705a470e8a9377e388b787f0
- Service: https://services1.arcgis.com/PGZ6rHy9gfyUWIVY/arcgis/rest/services/Glacier_National_Park_Ian_Mugambi_E0310114412023/FeatureServer
- Layer: `Fires` (`esriGeometryPolygon`)
- Owner: `kathuri.mugambi23_iggres`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
