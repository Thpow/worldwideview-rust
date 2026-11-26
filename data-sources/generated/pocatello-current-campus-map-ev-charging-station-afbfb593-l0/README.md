# Pocatello Current Campus Map — EV Charging Station

WorldWideView Rust data-source package for `arcgis.afbfb593aabe.l0`.

ArcGIS FeatureServer layer 'EV Charging Station' from 'Pocatello Current Campus Map'. The current ISU campus map for Pocatello, Idaho. Shows buildings, parking, ISU property area of interest aka AOI (defined by owned and/or maintained parcels), and landmarks. This map is designed for public use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=afbfb593aabe4227b2cda18c98569034
- Service: https://services1.arcgis.com/z5tlnpYHokW9isdE/arcgis/rest/services/PocatelloCurrentCampusMap/FeatureServer
- Layer: `EV Charging Station` (`esriGeometryPoint`)
- Owner: `entrjess`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
