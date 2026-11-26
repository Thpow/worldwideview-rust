# Socioeconomic BG — Socioeconomic Status

WorldWideView Rust data-source package for `arcgis.b887ce2c91d7.l14`.

ArcGIS FeatureServer layer 'Socioeconomic Status' from 'Socioeconomic_BG'. To show socioeconomic status theme by block group in Boulder County. This layer uses 2020-2024 ACS (5-year estimate) data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b887ce2c91d743dbbdb5c6d4e2303ae4
- Service: https://services3.arcgis.com/0jWpHMuhmHsukKE3/arcgis/rest/services/Socioeconomic_Theme/FeatureServer
- Layer: `Socioeconomic Status` (`esriGeometryPolygon`)
- Owner: `mwatson@bouldercounty.gov_bouldercounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
