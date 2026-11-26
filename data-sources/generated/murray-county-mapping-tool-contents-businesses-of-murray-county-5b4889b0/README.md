# Murray County Mapping Tool Contents — Businesses of Murray County

WorldWideView Rust data-source package for `arcgis.5b4889b054e9.l10`.

ArcGIS FeatureServer layer 'Businesses of Murray County' from 'Murray County Mapping Tool Contents'. This map layer contains the updated layers used un the Murray County mapping tool and associated StoryMap. It was updated on 6/22/2021 to abide by a request from the Minnesota Department of Commerce to remove geospatial information relevant to electric infrastructure. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b4889b054e94659aeaf3a995987ca3c
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/Murray_County_Mapping_Tool_Contents/FeatureServer
- Layer: `Businesses of Murray County` (`esriGeometryPoint`)
- Owner: `hans4732_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
