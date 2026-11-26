# District Parcels — Special District Tax Parcels

WorldWideView Rust data-source package for `arcgis.e5ede6f2523c.l0`.

ArcGIS FeatureServer layer 'Special District Tax Parcels' from 'District Parcels'. Special district tax parcel polygons with ownership in Vilas County, Wisconsin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5ede6f2523c4b698e78eaec149f43d2
- Service: https://maps.vilascountywi.gov/vilasgis/rest/services/V4/DistrictTaxParcels/FeatureServer
- Layer: `Special District Tax Parcels` (`esriGeometryPolygon`)
- Owner: `adamg.vilas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
