# Transportation — Bikeshare Stations

WorldWideView Rust data-source package for `arcgis.43726c29f86d.l0`.

ArcGIS FeatureServer layer 'Bikeshare Stations' from 'Transportation'. Transportation built assets in Richmond, Virginia

- ArcGIS item: https://www.arcgis.com/home/item.html?id=43726c29f86d404db0944673feaf8ea4
- Service: https://services1.arcgis.com/k3vhq11XkBNeeOfM/arcgis/rest/services/Transportation1/FeatureServer
- Layer: `Bikeshare Stations` (`esriGeometryPoint`)
- Owner: `SustainabilityOffice_cor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
