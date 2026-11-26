# SAairports

WorldWideView Rust data-source package for `arcgis.04a7420f2d85.l0`.

ArcGIS FeatureServer layer 'SAairports' from 'SAairports'. Airports of the world crowdsourced from OurAirports.com Updated Feb 2024 This provides a database of worldwide airport locations and aviation information. It includes information about large, medium and small airports and heliports. Licence: All the aviation data has been released into Public Domain by OurAirports.com, Megginson Technologies Ltd.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04a7420f2d854dbf9c60f268c2a4bfe9
- Service: https://services9.arcgis.com/F0CjV9xC6jjwGA9r/arcgis/rest/services/SAairports/FeatureServer
- Layer: `SAairports` (`esriGeometryPoint`)
- Owner: `megancole_acdi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
