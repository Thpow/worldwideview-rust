# National Weather Service Damage Assessment Toolkit

WorldWideView Rust data-source package for `arcgis.1ec310977a97.l0`.

ArcGIS FeatureServer layer 'Damage Points SDE' from 'National Weather Service Damage Assessment Toolkit'. Damage Assessment Tookit QC'd Data (point/polylines/polygons)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1ec310977a974db78bd15421ad8f85e1
- Service: https://services.dat.noaa.gov/arcgis/rest/services/nws_damageassessmenttoolkit/DamageViewer/FeatureServer
- Layer: `Damage Points SDE` (`esriGeometryPoint`)
- Owner: `rbagby_gema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
