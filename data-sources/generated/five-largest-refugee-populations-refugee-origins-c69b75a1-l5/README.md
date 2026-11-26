# Five Largest Refugee Populations — Refugee Origins

WorldWideView Rust data-source package for `arcgis.c69b75a12ca6.l5`.

ArcGIS FeatureServer layer 'Refugee_Origins' from 'Five Largest Refugee Populations'. Migration routes for the five largest refugee populations in modern US history. Proportional symbols represent the population of refugees from each origin country and line thicknesses represent the number of refugees migrated to each destination. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c69b75a12ca64324a0109d48db735f6d
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/Refugees/FeatureServer
- Layer: `Refugee_Origins` (`esriGeometryPoint`)
- Owner: `University_of_Minnesota`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
