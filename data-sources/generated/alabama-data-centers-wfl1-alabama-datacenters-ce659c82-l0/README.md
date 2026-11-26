# Alabama Data Centers

WorldWideView Rust data-source package for `arcgis.ce659c820799.l0`.

ArcGIS FeatureServer layer 'Alabama_DataCenters' from 'Alabama_Data_Centers_WFL1'. This application represents Alabama Rivers Alliance’s map of data centers, proposals, and local regulation around Alabama. Hyperscale AI data center projects are popping up all across the Southeast. This map shows data center proposals, existing or expanding facilities, and communities where data center regulations have been passed, based on public

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce659c82079940809e341c89da0e2385
- Service: https://services8.arcgis.com/UbIjw9ztmixS85RG/arcgis/rest/services/Alabama_Data_Centers_WFL1/FeatureServer
- Layer: `Alabama_DataCenters` (`esriGeometryPoint`)
- Owner: `alabamarivers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
