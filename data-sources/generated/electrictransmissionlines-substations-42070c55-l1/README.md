# Electric Transmission Lines — Substations

WorldWideView Rust data-source package for `arcgis.42070c55bdc5.l1`.

ArcGIS FeatureServer layer 'Substations' from 'ElectricTransmissionLines'. Electric Transmission Lines for Klamath County, Oregon

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42070c55bdc548779987f43181672bbb
- Service: https://services.arcgis.com/H6Mh1bySxR4oHx6x/arcgis/rest/services/ElectricTransmissionLines/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `ewilde`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
