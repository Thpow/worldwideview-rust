# Parcels Tax Data Portal — Parcels Tax Data

WorldWideView Rust data-source package for `arcgis.62f35c205ecc.l0`.

ArcGIS FeatureServer layer 'ParcelsTaxData' from 'Parcels Tax Data Portal'. These parcels are from Sevier County Portal added to AGOL via URL.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=62f35c205ecc4866898271749beac666
- Service: https://maps.sevier.utah.gov/server/rest/services/ParcelsTaxData/FeatureServer
- Layer: `ParcelsTaxData` (`esriGeometryPolygon`)
- Owner: `SCGIS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
