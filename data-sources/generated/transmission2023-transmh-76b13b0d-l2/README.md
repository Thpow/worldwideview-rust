# Transmission2023 — TransMH

WorldWideView Rust data-source package for `arcgis.76b13b0da1de.l2`.

ArcGIS FeatureServer layer 'TransMH' from 'Transmission2023'. Map created displaying on the 34.5/115kV Transmission lines on for easy viewing.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=76b13b0da1de4e2aa95d08d5715e2cef
- Service: https://services7.arcgis.com/BZ77GYF7QQ0XBFM5/arcgis/rest/services/Transmission2023/FeatureServer
- Layer: `TransMH` (`esriGeometryPoint`)
- Owner: `martinogo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
