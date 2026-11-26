# RDN Zoning OCP Lookup data — Address Points

WorldWideView Rust data-source package for `arcgis.c0e737cedc31.l1`.

ArcGIS FeatureServer layer 'Address Points' from 'RDNZoningOCPLookup_data'. This feature service contains the layers used in the RDN Planning & Landuse Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0e737cedc314c09aa21926ba5323bc6
- Service: https://services5.arcgis.com/ljirwBn328byHlxq/arcgis/rest/services/RDNZoningOCPLookup_FME/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `RegionalDistrictofNanaimo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
