# Airport District — T23 Survey Data Jetport

WorldWideView Rust data-source package for `arcgis.e89986362119.l18`.

ArcGIS FeatureServer layer 'T23_Survey_Data_JETPORT' from 'AIRPORT_DISTRICT_gdb'. The Darlington County Airport District includes the Hartsville Airport and Darlington Jetport

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e899863621194d4ea537c1095a5cc3be
- Service: https://services5.arcgis.com/8FJikaProY6O3ncx/arcgis/rest/services/AIRPORT_DISTRICT_gdb/FeatureServer
- Layer: `T23_Survey_Data_JETPORT` (`esriGeometryPoint`)
- Owner: `mpeshoff_darco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
