# NZ Schools Directory — School Directory New Zealand

WorldWideView Rust data-source package for `arcgis.30279c32565f.l0`.

ArcGIS FeatureServer layer 'School_Directory_New_Zealand' from 'NZ Schools Directory'. This layer contains schools in New Zealand sourced from the Ministry of Education. This layer shows the location of schools, address information and key figures about the school. This layer is update daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=30279c32565f4056b898e57551a441b7
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/Schools_Directory_New_Zealand/FeatureServer
- Layer: `School_Directory_New_Zealand` (`esriGeometryPoint`)
- Owner: `eaglegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
