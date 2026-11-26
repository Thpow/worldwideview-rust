# Parcels — Parcel labels

WorldWideView Rust data-source package for `arcgis.a93185c4bb75.l1`.

ArcGIS FeatureServer layer 'Parcel labels' from 'Parcels'. Polygons representing Grant County, Washington land parcels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a93185c4bb754c15b6af05d9d0d6bc04
- Service: https://services2.arcgis.com/hQZvdtFxRzJpMtdS/arcgis/rest/services/Parcels/FeatureServer
- Layer: `Parcel labels` (`esriGeometryPoint`)
- Owner: `Admin_GrantCoWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
