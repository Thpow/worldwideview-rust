# Tax Parcels — Tax Parcel (nate.r21)

WorldWideView Rust data-source package for `arcgis.ddbb1314362a.l0`.

ArcGIS FeatureServer layer 'Tax Parcel' from 'Tax Parcels'. Real property areas combined with assessing and tax information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ddbb1314362a4ae49ed9566135f72536
- Service: https://gis.crowwing.us/cwc_external_main/rest/services/AssessmentInformation/TaxParcels_public/FeatureServer
- Layer: `Tax Parcel` (`esriGeometryPolygon`)
- Owner: `nate.r21`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
