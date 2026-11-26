# KYTC - Aviation Permit Check Boundaries

WorldWideView Rust data-source package for `arcgis.2450cc66cc13.l0`.

ArcGIS FeatureServer layer 'Aviation Permit Check Boundaries' from 'KYTC - Aviation Permit Check Boundaries'. This feature service shows Aviation Permit Check Boundaries, zones surrounding public and private airports in Kentucky with runways longer than 2,900 feet that are monitored by the Kentucky Aviation Zoning Commission (KAZC) to regulate activities that could affect air traffic.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2450cc66cc134a59b0eb622c7d186e1a
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/Aviation_Permit_Check_Boundaries/FeatureServer
- Layer: `Aviation Permit Check Boundaries` (`esriGeometryPolygon`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
