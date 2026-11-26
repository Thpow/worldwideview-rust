# Devices — Total Households with No Device

WorldWideView Rust data-source package for `arcgis.ef0e3db00868.l0`.

ArcGIS FeatureServer layer 'Total Households with No Device' from 'Devices_WFL1'. A map of access to devices by county across North Carolina, as a component of digital equity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ef0e3db008684002a9713031bd6fd915
- Service: https://services5.arcgis.com/mSDBiLWaIfH92NqI/arcgis/rest/services/Devices_WFL1/FeatureServer
- Layer: `Total Households with No Device` (`esriGeometryPolygon`)
- Owner: `stephanie.edwards_nconemap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
