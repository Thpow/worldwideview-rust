# Offshore Wind - Export Cables (Proposed or Installed)

WorldWideView Rust data-source package for `arcgis.543f73764529.l15`.

ArcGIS FeatureServer layer 'Export Cables (Proposed or Installed)' from 'Offshore Wind - Export Cables (Proposed or Installed)'. These lines which represent the installed or proposed locations of the "Export Cable" portions of a wind farm show the current plans that the developers of the wind farms intend to build. Note that until installation occurs, these locations can change.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=543f737645294d4e994059a5941d8133
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/Export_Cables_(Proposed_or_Installed)_view/FeatureServer
- Layer: `Export Cables (Proposed or Installed)` (`esriGeometryPolyline`)
- Owner: `BOEM_GeoSEAS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
