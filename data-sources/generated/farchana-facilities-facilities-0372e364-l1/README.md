# Farchana Facilities

WorldWideView Rust data-source package for `arcgis.0372e3643624.l1`.

ArcGIS FeatureServer layer 'Facilities' from 'Farchana_Facilities'. Facilities in Farchana Refugee Camp (Chad).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0372e36436244a54bb5a18a621931d36
- Service: https://services.arcgis.com/qovwaCdMoEzUUFzS/arcgis/rest/services/Farchana_Facilities_/FeatureServer
- Layer: `Facilities` (`esriGeometryPoint`)
- Owner: `hqmap_unhcr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
