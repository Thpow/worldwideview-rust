# GFC Boundaries and Offices — GFC Office Locations

WorldWideView Rust data-source package for `arcgis.3d6704586ce8.l1`.

ArcGIS FeatureServer layer 'GFC Office Locations' from 'GFC Boundaries and Offices'. GFC Regions GFC offices, and generic county layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d6704586ce84f1a8240a02de27a0d76
- Service: https://services2.arcgis.com/iXA1dC6ldRMKRwra/arcgis/rest/services/GFC_Offices_Offline/FeatureServer
- Layer: `GFC Office Locations` (`esriGeometryPoint`)
- Owner: `admin_GFCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
