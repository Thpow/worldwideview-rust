# Emergency Cooling Centres: CoolingCentres

WorldWideView Rust data-source package for `arcgis.9638e26de5a8.l0`.

ArcGIS FeatureServer layer 'CoolingCentres' from 'Emergency Cooling Centres'. This service maps emergency Cooling Centres, providing current status and location details to support public safety during extreme temperature events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9638e26de5a84e0d94dc3184ee29a893
- Service: https://services1.arcgis.com/UQRxibT91qYLnH5x/arcgis/rest/services/Data_-_Cooling_Centres_(view)/FeatureServer
- Layer: `CoolingCentres` (`esriGeometryPoint`)
- Owner: `RDCO_EOC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
