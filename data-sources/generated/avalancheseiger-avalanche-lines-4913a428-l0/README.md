# Avalanches Eiger — Avalanche lines

WorldWideView Rust data-source package for `arcgis.4913a4286fe4.l0`.

ArcGIS FeatureServer layer 'Avalanche_lines' from 'AvalanchesEiger'. Avalanches around the Eiger

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4913a4286fe446ea9e4047c3def83e7e
- Service: https://services1.arcgis.com/ynrhvxkMnilzBRVg/arcgis/rest/services/AvalanchesEiger/FeatureServer
- Layer: `Avalanche_lines` (`esriGeometryPolyline`)
- Owner: `CityEngine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
