# Water Hydrant (opendata goldcoast)

WorldWideView Rust data-source package for `arcgis.e7e858fce717.l0`.

ArcGIS FeatureServer layer 'Water Hydrant' from 'Water Hydrant'. This layer shows the location of water hydrants on the Gold Coast.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7e858fce71741f2b4d70abdd361dee5
- Service: https://services.arcgis.com/3vStCH7NDoBOZ5zn/arcgis/rest/services/Water_Hydrant/FeatureServer
- Layer: `Water Hydrant` (`esriGeometryPoint`)
- Owner: `opendata_goldcoast`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
