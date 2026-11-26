# Historic Districts (Lee County FLGIS)

WorldWideView Rust data-source package for `arcgis.826e6ec1bb6d.l0`.

ArcGIS FeatureServer layer 'HistoricDistricts' from 'Historic Districts'. Historic districts and resources in unincorporated Lee County, Florida

- ArcGIS item: https://www.arcgis.com/home/item.html?id=826e6ec1bb6d41e4b8e0a9d0b7b17838
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/HistoricDistricts/FeatureServer
- Layer: `HistoricDistricts` (`esriGeometryPolygon`)
- Owner: `LeeCountyFLGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
