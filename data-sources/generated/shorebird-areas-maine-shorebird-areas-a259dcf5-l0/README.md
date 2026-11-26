# Maine Shorebird Areas

WorldWideView Rust data-source package for `arcgis.a259dcf5a252.l0`.

ArcGIS FeatureServer layer 'Maine Shorebird Areas' from 'Shorebird Areas'. Shorebird feeding and roosting areas that qualify as Significant Wildlife Habitat under Maine's Natural Resources Protection Act as mapped by the Maine Department of Inland Fisheries and Wildlife.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a259dcf5a25249bf833a2e6a2ef457cd
- Service: https://services1.arcgis.com/RbMX0mRVOFNTdLzd/arcgis/rest/services/ShorebirdAreas/FeatureServer
- Layer: `Maine Shorebird Areas` (`esriGeometryPolygon`)
- Owner: `Jason.Czapiga@maine.gov_maine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
