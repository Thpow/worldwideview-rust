# Sea Level Rise - Projections (Local Authority)

WorldWideView Rust data-source package for `arcgis.922c68b93fa3.l0`.

ArcGIS FeatureServer layer 'Sea Level Rise - Projections (Local Authority) v1' from 'Sea Level Rise - Projections (Local Authority) v2'. Relative sea level rise (i.e. including land movements). Values are decadal changes, in cm, relative to a 1981-2000 baseline. The data source is a set of international climate models from the Coupled Model Intercomparison Project (CMIP5), produced on a 12km grid. The projections cover a range of emissions scenarios (RCP2.6, 4.5, 8.5). Values are gi

- ArcGIS item: https://www.arcgis.com/home/item.html?id=922c68b93fa347e3918b0c90ca21724f
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/sea_level_rise_projections_local_authority_v1/FeatureServer
- Layer: `Sea Level Rise - Projections (Local Authority) v1` (`esriGeometryPolygon`)
- Owner: `MetOffice_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
