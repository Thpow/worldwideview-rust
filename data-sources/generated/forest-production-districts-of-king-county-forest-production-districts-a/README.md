# Forest Production Districts of King County — Forest Production Districts

WorldWideView Rust data-source package for `arcgis.af749b7d09f5.l0`.

ArcGIS FeatureServer layer 'Forest Production Districts' from 'Forest Production Districts of King County'. An official landuse category of King County Comprehensive plan. All official landuse categories must be mapped. This is used in DDES' custom application Parcel Information Report - checks to see if a selected parcel falls within this layer's area and returns a Y or N.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af749b7d09f5426c9cac63f93e6830b5
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/FORPDDST_AREA_205/FeatureServer
- Layer: `Forest Production Districts` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
