# Verde River Watershed — Spring Reported

WorldWideView Rust data-source package for `arcgis.5864142f56d7.l0`.

ArcGIS FeatureServer layer 'Spring Reported' from 'Verde River Watershed'. Springs in the Verde River watershed reported by the Springs Stewardship Institute. Sensitive data are not included.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5864142f56d7441da3d37e2e234608ef
- Service: https://services.arcgis.com/r8z6f1eNwEcppkVd/arcgis/rest/services/Verde_River_Watershed/FeatureServer
- Layer: `Spring Reported` (`esriGeometryPoint`)
- Owner: `springstewardship`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
