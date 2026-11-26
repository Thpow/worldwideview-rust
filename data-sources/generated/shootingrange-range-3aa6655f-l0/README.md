# Shooting Range (LDWF Arcgis1)

WorldWideView Rust data-source package for `arcgis.3aa6655ff306.l0`.

ArcGIS FeatureServer layer 'Range' from 'ShootingRange'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3aa6655ff3064197a49e19cf9052c50a
- Service: https://services1.arcgis.com/6euNCaGPCgCzgAVF/arcgis/rest/services/ShootingRange/FeatureServer
- Layer: `Range` (`esriGeometryPoint`)
- Owner: `LDWF_ArcGIS1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
