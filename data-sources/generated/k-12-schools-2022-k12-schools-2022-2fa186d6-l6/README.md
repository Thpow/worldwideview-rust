# K-12 Schools 2022: K12_Schools_2022

WorldWideView Rust data-source package for `arcgis.2fa186d69204.l6`.

ArcGIS FeatureServer layer 'K12_Schools_2022' from 'K-12 Schools 2022'. Updated ACTIVE K-12 schools in the SACOG region. Includes physical location and descriptors of currently open public and private K-12 schools with 6 students or more. CDS, enrollment, and employment info is pulled from California Department of Education (CDE) for public and some private schools. *12/11/23 Update: Added Title by year designation and

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2fa186d69204400d96800d1b62206a52
- Service: https://services6.arcgis.com/YBp5dUuxCMd8W1EI/arcgis/rest/services/K12_Schools_2022/FeatureServer
- Layer: `K12_Schools_2022` (`esriGeometryPoint`)
- Owner: `SACOG_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
