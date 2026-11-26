# Campus Services — AED

WorldWideView Rust data-source package for `arcgis.9488bead2cef.l0`.

ArcGIS FeatureServer layer 'AED' from 'CampusServices'. ASU services for the ASU campus maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9488bead2cef470abee6009efcc7bad6
- Service: https://services5.arcgis.com/aYs2RC3pluEvAuE3/arcgis/rest/services/CampusServices/FeatureServer
- Layer: `AED` (`esriGeometryPoint`)
- Owner: `kahenrik_asuadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
