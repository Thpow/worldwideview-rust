# Annual Average Temperature Change - Projections (12km)

WorldWideView Rust data-source package for `arcgis.cf8f426fffde.l334`.

ArcGIS FeatureServer layer 'annual_average_temperature_change_projections_12km' from 'Annual Average Temperature Change - Projections (12km)'. Projections of changes in annual average air temperature (°C change relative to a 1981-2000 baseline) for a range of future warming levels from the UK Climate Projections (UKCP18). Provided on a 12km British National Grid (BNG). This dataset forms part of the Met Office’s Climate Data Portal service where other datasets can be found: https://climat

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf8f426fffde4956af27a38857cd55b9
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/Annual_Average_Temperature_Change___Projections_12km_grid/FeatureServer
- Layer: `annual_average_temperature_change_projections_12km` (`esriGeometryPolygon`)
- Owner: `MetOffice_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
