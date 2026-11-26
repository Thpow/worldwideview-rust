# Agriculture and Farming — Rosco Livestock within buffer

WorldWideView Rust data-source package for `arcgis.9471a149d81b.l0`.

ArcGIS FeatureServer layer 'Rosco_Livestock_within_buffer' from 'Agriculture_and_Farming'. This grouped layer holds several layers on the agriculture and farming of Co. Roscommon with a 10km buffer. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9471a149d81b42afbd076ac2932b6f04
- Service: https://services6.arcgis.com/HUP9nOAGSEOUUsmE/arcgis/rest/services/Agriculture_and_Farming/FeatureServer
- Layer: `Rosco_Livestock_within_buffer` (`esriGeometryPolygon`)
- Owner: `dominic.robinson_UCDIreland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
