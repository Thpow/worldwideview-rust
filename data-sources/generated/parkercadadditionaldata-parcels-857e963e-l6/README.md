# Parker CAD Additional Data — Parcels

WorldWideView Rust data-source package for `arcgis.857e963eabd8.l6`.

ArcGIS FeatureServer layer 'Parcels' from 'ParkerCADAdditionalData'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=857e963eabd8443a94af684a6b97777c
- Service: https://services.arcgis.com/79g1H99xInKSRRK3/arcgis/rest/services/ParkerCADAdditionalData/FeatureServer
- Layer: `Parcels` (`esriGeometryPolygon`)
- Owner: `bis_parkercad`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
