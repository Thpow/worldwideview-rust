# Tax Parcels — Tax Parcel

WorldWideView Rust data-source package for `arcgis.3624b2aed63b.l0`.

ArcGIS FeatureServer layer 'Tax Parcel' from 'Tax Parcels'. Real property areas combined with assessing and tax information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3624b2aed63b47bca4c7610156d65abd
- Service: https://gis.co.polk.mn.us/arcgis/rest/services/Assessor/TaxParcels/FeatureServer
- Layer: `Tax Parcel` (`esriGeometryPolygon`)
- Owner: `PolkGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
