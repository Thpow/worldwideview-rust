# Emergency Warming Centres — Cooling Centres

WorldWideView Rust data-source package for `arcgis.ae3db5dc085a.l0`.

ArcGIS FeatureServer layer 'CoolingCentres' from 'Emergency Warming Centres'. Public - Spatial data service showing locations and status of emergency Warming Centres for use during temperature events.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae3db5dc085a41c3853061b87e410ff6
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
