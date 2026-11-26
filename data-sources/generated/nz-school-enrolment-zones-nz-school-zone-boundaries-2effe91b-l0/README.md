# NZ School Enrolment Zones — NZ School Zone boundaries

WorldWideView Rust data-source package for `arcgis.2effe91b31fc.l0`.

ArcGIS FeatureServer layer 'NZ School Zone boundaries' from 'NZ School Enrolment Zones'. This layer contains the NZ School Enrolment Zone boundaries by the Ministry of Education. School enrolment zones stop schools from getting overcrowded, and give children who live in the school area a guarantee that they can go to their local school.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2effe91b31fc40d39434c35491e844c5
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/NZ_School_Zone_boundaries/FeatureServer
- Layer: `NZ School Zone boundaries` (`esriGeometryPolygon`)
- Owner: `eaglegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
