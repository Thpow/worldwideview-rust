# Police District: Police District

WorldWideView Rust data-source package for `arcgis.cd016ac1433f.l0`.

ArcGIS FeatureServer layer 'Police District' from 'Police District'. The City of Calgary is broken down into 8 police districts. These districts are a geographical representation which help centralize police offices within the communities to ensure quick response to community needs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd016ac1433f49ce844353e9b00594df
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Police_District/FeatureServer
- Layer: `Police District` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
