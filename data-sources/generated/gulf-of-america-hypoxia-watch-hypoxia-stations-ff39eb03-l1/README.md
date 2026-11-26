# Gulf of America Hypoxia Watch — Hypoxia Stations

WorldWideView Rust data-source package for `arcgis.ff39eb034e38.l1`.

ArcGIS FeatureServer layer 'Hypoxia Stations' from 'Gulf of America Hypoxia Watch'. CTD station locations, Dissolved Oxygen contours, and reference layers from the Gulf of America Hypoxia Watch project, 2001 to the present.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff39eb034e3843ec8cd79d7141b1b8f0
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Hypoxia/FeatureServer
- Layer: `Hypoxia Stations` (`esriGeometryPoint`)
- Owner: `ncei_cds_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
