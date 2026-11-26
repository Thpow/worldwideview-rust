# Airports Hosted — Airport Runways

WorldWideView Rust data-source package for `arcgis.c591bd422800.l0`.

ArcGIS FeatureServer layer 'Airport Runways' from 'Airports_Hosted'. Airfields (boundaries and runways) in the Municipality of Anchorage

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c591bd4228004216abddf200617fb59a
- Service: https://services2.arcgis.com/Ce3DhLRthdwbHlfF/arcgis/rest/services/Airports_Hosted/FeatureServer
- Layer: `Airport Runways` (`esriGeometryPolygon`)
- Owner: `MOA_HostedServices`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
