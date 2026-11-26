# UDOT Avalanche Support — Backcountry Ski Areas

WorldWideView Rust data-source package for `arcgis.4c5ba13268cf.l0`.

ArcGIS FeatureServer layer 'Backcountry Ski Areas' from 'UDOTAvalanche_Support'. This is to support the avalache boundary polygons. It is to help identify landmarks and features of Big Cottonwood, Little Cottonwood, American Fork and Provo Canyons

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c5ba13268cf4cd18348a8033f3fe2e2
- Service: https://services.arcgis.com/pA2nEVnB6tquxgOW/arcgis/rest/services/UDOTAvalanche_Support/FeatureServer
- Layer: `Backcountry Ski Areas` (`esriGeometryPoint`)
- Owner: `bteran@utah.gov_uplan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
