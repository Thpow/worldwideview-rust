# Country of Origin — Country of Origin 3

WorldWideView Rust data-source package for `arcgis.05439f707c3b.l0`.

ArcGIS FeatureServer layer 'Country of Origin 3' from 'Country of Origin'. This layer tells part of the incredibly complex global story of people of concern using data (2023) from the United Nations Refugee Agency.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05439f707c3b4a9892a79bde38ce440e
- Service: https://services7.arcgis.com/iFGeGXTAJXnjq0YN/arcgis/rest/services/Country_of_Origin_3/FeatureServer
- Layer: `Country of Origin 3` (`esriGeometryPolygon`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
