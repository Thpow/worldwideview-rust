# Vehicle Detectors — traffic detectors

WorldWideView Rust data-source package for `arcgis.47d17ff3ce66.l0`.

ArcGIS FeatureServer layer 'traffic detectors' from 'Vehicle Detectors'. This dataset contains information about traffic detectors deployed at signalized intersections in the City of Austin, Texas. The data is maintained by the Arterial Management Division of the City of Austin Transportation Department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=47d17ff3ce664849a16b9974979cd12e
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/traffic_detectors/FeatureServer
- Layer: `traffic detectors` (`esriGeometryPoint`)
- Owner: `ATD_Publisher_Scripts`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
