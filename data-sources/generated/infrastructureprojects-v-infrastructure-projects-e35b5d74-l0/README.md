# Infrastructure Projects v — Infrastructure Projects

WorldWideView Rust data-source package for `arcgis.e35b5d74ba20.l0`.

ArcGIS FeatureServer layer 'Infrastructure Projects' from 'InfrastructureProjects_v'. Infrastructure projects in St. Johns County by the Public Works Department. These projects are identified by Project Managers of the Capital Improvement Project Program which is responsible for maintenance and improvement of public infrastructure. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e35b5d74ba204b16b019d0d6c79e6a69
- Service: https://services.arcgis.com/EzsazWbpzy8Fv5VV/arcgis/rest/services/InfrastructureProjects_v/FeatureServer
- Layer: `Infrastructure Projects` (`esriGeometryPolygon`)
- Owner: `sjcpwd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
