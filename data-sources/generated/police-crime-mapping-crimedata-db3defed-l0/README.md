# Police Crime Mapping — CrimeData

WorldWideView Rust data-source package for `arcgis.db3defed7a89.l0`.

ArcGIS FeatureServer layer 'CrimeData' from 'Police_Crime_Mapping'. The source of the Crime data is derived from the Long Beach Police department - Records Management System (RMS) during the past six months and is updated on a weekly basis. Crime records are categorized by the UCR code or 'Crime Type' that can be filtered by Reported Date, Day of Week, Hour of Day, or Crime Type category. For more information, plea

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db3defed7a894a6088b98ec16b4b5dfa
- Service: https://services6.arcgis.com/yCArG7wGXGyWLqav/arcgis/rest/services/Police_Crime_Mapping/FeatureServer
- Layer: `CrimeData` (`esriGeometryPoint`)
- Owner: `arcgis_clb`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
