# Waterway Facilities

WorldWideView Rust data-source package for `arcgis.add3e1dd49a4.l1`.

ArcGIS FeatureServer layer 'Facilities' from 'Waterway Facilities'. This service provides mapped locations and supporting details for facilities and services along Waterways Ireland waterways, including toilets, showers, laundry, water points, shore power, pump-out services, and canoe launching points.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=add3e1dd49a446c2a5ac896f030c0b67
- Service: https://services.arcgis.com/dYoxQ9gPdVpFX6Th/arcgis/rest/services/Facilities_(Public_View)/FeatureServer
- Layer: `Facilities` (`esriGeometryPoint`)
- Owner: `WaterwaysIre`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
