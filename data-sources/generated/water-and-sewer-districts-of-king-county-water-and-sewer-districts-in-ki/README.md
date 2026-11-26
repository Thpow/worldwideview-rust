# Water and Sewer Districts of King County — Water and Sewer Districts in King County

WorldWideView Rust data-source package for `arcgis.16953462dca2.l0`.

ArcGIS FeatureServer layer 'Water and Sewer Districts in King County' from 'Water and Sewer Districts of King County'. Combined water and sewer district boundaries for election purposes. Corporate municipal district boundaries are not the same as water service or sewer service areas of the districts. Only voters within the incorporated boundaries are eligible to vote on district issues.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=16953462dca248a0877a4d96555bdad5
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/WSDST_AREA_419/FeatureServer
- Layer: `Water and Sewer Districts in King County` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
