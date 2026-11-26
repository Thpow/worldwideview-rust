# Offshore Wind Lease Outlines

WorldWideView Rust data-source package for `arcgis.709831444a23.l8`.

ArcGIS FeatureServer layer 'Offshore Wind Lease Outlines' from 'Offshore Wind Lease Outlines'. These data are an outline version of offshore wind leases managed by the Bureau of Ocean Energy Management (BOEM).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=709831444a234968966667d84bcc0357
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/Wind_Lease_Boundaries__BOEM_/FeatureServer
- Layer: `Offshore Wind Lease Outlines` (`esriGeometryPolygon`)
- Owner: `BOEM_GeoSEAS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
