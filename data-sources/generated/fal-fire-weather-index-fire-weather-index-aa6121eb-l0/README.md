# FAL - Fire Weather Index: Fire Weather Index

WorldWideView Rust data-source package for `arcgis.aa6121eb19eb.l0`.

ArcGIS FeatureServer layer 'Fire Weather Index' from 'FAL - Fire Weather Index'. This layer represents the authoritative Fire Weather Index (FWI) layer. This layer is designed to illustrate the FWI regions, their respective fire weather index, and any pertinent fire bans in place. It is updated daily at 1:10 PM NST.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa6121eb19eb425a834c33bb3eb7679f
- Service: https://services8.arcgis.com/aCyQID5qQcyrJMm2/arcgis/rest/services/FB_FWI_RO/FeatureServer
- Layer: `Fire Weather Index` (`esriGeometryPolygon`)
- Owner: `AdrianRicketts@gov.nl.ca_GNL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
