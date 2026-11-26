# Facilities

WorldWideView Rust data-source package for `arcgis.bfac6c6caea8.l0`.

ArcGIS FeatureServer layer 'Facilities' from 'Facilities'. Using this as our primary map since Aug 7, 2025 Use the script in the "Factory Farm Watch" repository to export updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bfac6c6caea84224a12cc4e6dde9bc99
- Service: https://services6.arcgis.com/vgIwKKVrFUgB3dTT/arcgis/rest/services/Facilities/FeatureServer
- Layer: `Facilities` (`esriGeometryPoint`)
- Owner: `LewisFinn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
