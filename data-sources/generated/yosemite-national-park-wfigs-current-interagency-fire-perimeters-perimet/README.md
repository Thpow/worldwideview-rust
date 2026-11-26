# Yosemite National Park - WFIGS Current Interagency Fire Perimeters

WorldWideView Rust data-source package for `arcgis.e3e1b6f20c35.l0`.

ArcGIS FeatureServer layer 'Perimeters' from 'Yosemite National Park - WFIGS Current Interagency Fire Perimeters'. Current fire perimeters in Yosemite National Park from the WFIGS (Wildland Fire Interagency Geospatial Services).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3e1b6f20c354470afd0aabfbe14d324
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/WFIGS_Interagency_Perimeters_Current/FeatureServer
- Layer: `Perimeters` (`esriGeometryPolygon`)
- Owner: `YOSE_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
