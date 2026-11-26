# NZTA Highway Information — Road Events (Open.Data NZTA)

WorldWideView Rust data-source package for `arcgis.ff0c25d3abcc.l0`.

ArcGIS FeatureServer layer 'Road Events' from 'NZTA Highway Information'. This service is used to visualise road events and road area events extracted from the Traffic and Travel Data System via an API service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff0c25d3abcc49668703f0e8c2cfdf83
- Service: https://services.arcgis.com/CXBb7LAjgIIdcsPt/arcgis/rest/services/NZTA_Highway_Information/FeatureServer
- Layer: `Road Events` (`esriGeometryPoint`)
- Owner: `Open.Data_NZTA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
