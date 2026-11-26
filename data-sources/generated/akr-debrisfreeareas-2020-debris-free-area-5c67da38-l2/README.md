# AKR Debris Free Areas — 2020 Debris Free Area

WorldWideView Rust data-source package for `arcgis.5c67da384304.l2`.

ArcGIS FeatureServer layer '2020 Debris Free Area' from 'AKR_DebrisFreeAreas'. This dataset shows the debris-free areas in glacier covered areas across the state of Alaska from 1985 to 2020. These data were derived from a time series of Landsat data, supplemented with elevation data from the Alaska 5 m IfSAR digital elevation model (DEM). The spatial extent of the elevation data and the project objectives focused the study ar

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c67da3843044a7680a1e84164c62dc1
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/AKR_Glacier_Change_in_Alaska_DebrisFreeAreas_LYR/FeatureServer
- Layer: `2020 Debris Free Area` (`esriGeometryPolygon`)
- Owner: `mebyrne@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
