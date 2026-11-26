# Soils

WorldWideView Rust data-source package for `arcgis.21e059d7677a.l0`.

ArcGIS FeatureServer layer 'Soils' from 'Soils'. Soil Survey Geographic (SSURGO) Data prepared by soil scientists as part of the National Cooperative Soil Survey, clipped to Radford's City limits

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21e059d7677a42a68c93aba261908e29
- Service: https://services2.arcgis.com/uBVNRnvxMutOfx4V/arcgis/rest/services/Soils/FeatureServer
- Layer: `Soils` (`esriGeometryPolygon`)
- Owner: `SHensley_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
