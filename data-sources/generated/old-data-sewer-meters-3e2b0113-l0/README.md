# DATA Sewer — Meters

WorldWideView Rust data-source package for `arcgis.3e2b011354e9.l0`.

ArcGIS FeatureServer layer 'Meters' from 'OLD DATA _ Sewer'. Old sewer data from Lewiston laptop and J-U-B Engineers. FOR REFERENCE.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e2b011354e94586a2514855a2788c12
- Service: https://services1.arcgis.com/01N0rdEJfb2YJ3Yt/arcgis/rest/services/PUBLISH_Old_Data___Sewer/FeatureServer
- Layer: `Meters` (`esriGeometryPoint`)
- Owner: `LewistonCity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
